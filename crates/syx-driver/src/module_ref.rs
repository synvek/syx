use std::path::{Path, PathBuf};

use syx_diagnostics::{SourceFile, Span, SyxResult};

use crate::{driver_error_at, embedded_std};

#[derive(Debug, Clone)]
pub enum ModuleRef {
    File(PathBuf),
    #[allow(dead_code)] // retained for embedded_std path keys / future ModuleRef::from_embedded
    Embedded {
        key: PathBuf,
        display_name: String,
        source: &'static str,
    },
    /// In-memory unit (e.g. merged same-package sources).
    Inline {
        key: PathBuf,
        display_name: String,
        source: String,
    },
}

impl ModuleRef {
    pub fn from_file(path: PathBuf) -> Self {
        Self::File(path)
    }

    pub fn from_inline(key: PathBuf, display_name: String, source: String) -> Self {
        Self::Inline {
            key,
            display_name,
            source,
        }
    }

    pub fn key(&self) -> PathBuf {
        match self {
            Self::File(path) => path.canonicalize().unwrap_or_else(|_| path.clone()),
            Self::Embedded { key, .. } | Self::Inline { key, .. } => key.clone(),
        }
    }

    pub fn load(&self) -> SyxResult<(PathBuf, SourceFile)> {
        match self {
            Self::File(path) => {
                let text = std::fs::read_to_string(path).map_err(|e| {
                    driver_error_at(
                        format!("Failed to read {}: {e}", path.display()),
                        None,
                        Span::DUMMY,
                        "D001",
                    )
                })?;
                let key = path.canonicalize().unwrap_or_else(|_| path.clone());
                Ok((key, SourceFile::new(path.display().to_string(), text)))
            }
            Self::Embedded {
                key,
                display_name,
                source,
            } => Ok((
                key.clone(),
                SourceFile::new(display_name.clone(), (*source).to_string()),
            )),
            Self::Inline {
                key,
                display_name,
                source,
            } => Ok((
                key.clone(),
                SourceFile::new(display_name.clone(), source.clone()),
            )),
        }
    }

    pub fn importer_path<'a>(&'a self, fallback: &'a Path) -> &'a Path {
        match self {
            Self::File(path) => path.as_path(),
            Self::Inline { key, .. } => key.as_path(),
            Self::Embedded { .. } => fallback,
        }
    }
}

pub fn embedded_module(path_str: &str) -> Option<ModuleRef> {
    let first = path_str.split('.').next().unwrap_or(path_str);
    if embedded_std::is_forbidden_import(first) {
        return None;
    }
    embedded_std::lookup(path_str).map(|(name, source)| {
        let hosted = embedded_std::ensure_syx_host_for(name, source);
        // Inline so SA-4 host prepend is owned (SYSTEM_SOURCE already hosts → no-op).
        ModuleRef::Inline {
            key: embedded_std::virtual_path(name),
            display_name: format!("<stdlib>/{name}.sy"),
            source: hosted,
        }
    })
}
