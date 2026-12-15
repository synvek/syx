//! SYX driver check_project / check_file face.
//! Extracted in S2-I225 (zero semantics).

use crate::{
    compile_file_with_options, compile_project_with_options, driver_error_at, DriverOptions,
    ModuleUnit,
};
use std::path::Path;
use syx_diagnostics::{SourceFile, Span, SyxDiagnostic, SyxResult};
use syx_parser::{Parser, MAX_COLLECTED_PARSE_DIAGNOSTICS};

pub fn check_project(root: &Path) -> Result<(), Vec<SyxDiagnostic>> {
    check_project_with_options(root, &DriverOptions::default())
}

/// Project `syx check`: aggregate capped parse multi-diag across package `.sy` files, then
/// linked compile if parse-clean. On semantic failure, surface every diagnostic the
/// authoritative pass already collected (≥2 independent errors). Build / run stay first-error.
pub fn check_project_with_options(
    root: &Path,
    options: &DriverOptions,
) -> Result<(), Vec<SyxDiagnostic>> {
    let mut diags = Vec::new();
    collect_project_parse_diagnostics(root, &mut diags).map_err(|e| vec![e])?;
    if !diags.is_empty() {
        return Err(diags);
    }
    let _guard = crate::diagnostic_sink::arm_diagnostic_sink();
    let compiled = compile_project_with_options(root, options).map(|_| ());
    let collected = crate::diagnostic_sink::take_diagnostics();
    fold_check_result(compiled, collected)
}

/// Walk package `.sy` files (same skip rules as service scan) and append parse_collecting diags.
fn collect_project_parse_diagnostics(dir: &Path, out: &mut Vec<SyxDiagnostic>) -> SyxResult<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir).map_err(|e| {
        driver_error_at(
            format!("Failed to read {}: {e}", dir.display()),
            None,
            Span::DUMMY,
            "D001",
        )
    })? {
        if out.len() >= MAX_COLLECTED_PARSE_DIAGNOSTICS {
            break;
        }
        let entry = entry.map_err(|e| {
            driver_error_at(
                format!("Failed to read entry: {e}"),
                None,
                Span::DUMMY,
                "D001",
            )
        })?;
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| {
                n == "tests" || n == "target" || n == ".sy-cache" || n == "node_modules"
            }) {
                continue;
            }
            if path.join("syx.toml").is_file() {
                continue;
            }
            collect_project_parse_diagnostics(&path, out)?;
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("sy") {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| {
            driver_error_at(
                format!("Failed to read {}: {e}", path.display()),
                None,
                Span::DUMMY,
                "D001",
            )
        })?;
        let source = SourceFile::new(path.display().to_string(), text);
        let outcome = Parser::parse_collecting(source);
        for err in outcome.errors {
            if out.len() >= MAX_COLLECTED_PARSE_DIAGNOSTICS {
                break;
            }
            out.push(err);
        }
    }
    Ok(())
}

/// Single-file `syx check`: capped parse multi-diag from `parse_collecting`.
/// When parse is clean, compile with the real pipeline (desugar, imports, prelude)
/// and, on failure, return every semantic diagnostic that pass collected.
///
/// One diagnostic stays the compile error so book `error=` tags keep their code.
/// Two or more independent errors are all reported. Build / run stay first-error.
pub fn check_file_with_options(
    path: &Path,
    options: &DriverOptions,
) -> Result<ModuleUnit, Vec<SyxDiagnostic>> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        vec![driver_error_at(
            format!("Failed to read {}: {e}", path.display()),
            None,
            Span::DUMMY,
            "D001",
        )]
    })?;
    let source = SourceFile::new(path.display().to_string(), text);
    let outcome = Parser::parse_collecting(source);
    if !outcome.errors.is_empty() {
        return Err(outcome.errors);
    }
    let _guard = crate::diagnostic_sink::arm_diagnostic_sink();
    let compiled = compile_file_with_options(path, options);
    let collected = crate::diagnostic_sink::take_diagnostics();
    fold_check_result(compiled, collected)
}

/// Prefer the collected set when it holds ≥2 real diagnostics; otherwise keep the
/// single compile failure (or success). `S045` is pre-desugar noise and is dropped.
fn fold_check_result<T>(
    compiled: Result<T, SyxDiagnostic>,
    collected: Vec<SyxDiagnostic>,
) -> Result<T, Vec<SyxDiagnostic>> {
    let useful: Vec<_> = collected
        .into_iter()
        .filter(|e| e.code.as_deref() != Some("S045"))
        .collect();
    match compiled {
        Ok(value) if useful.is_empty() => Ok(value),
        Ok(_) => Err(useful),
        Err(_) if useful.len() >= 2 => Err(useful),
        Err(err) => Err(vec![err]),
    }
}
