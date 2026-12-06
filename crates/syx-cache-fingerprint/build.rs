//! Bake cache version tag + rustc identity for warm-path zero-spawn (S3-I51/I52).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("crate under crates/")
        .to_path_buf();
    emit_rustc_version_env();
    emit_cache_version_tag_env(&root);
}

fn rustc_version_string() -> String {
    std::process::Command::new("rustc")
        .arg("-V")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_else(|| "unknown-rustc".into())
        .trim()
        .to_string()
}

fn emit_rustc_version_env() {
    let ver = rustc_version_string();
    println!("cargo:rustc-env=SYX_RUSTC_VERSION={ver}");
    println!("cargo:rerun-if-env-changed=RUSTC");
}

fn emit_cache_version_tag_env(root: &Path) {
    use sha2::{Digest, Sha256};
    let pkg = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let rustc = rustc_version_string();
    let mut hasher = Sha256::new();
    hasher.update(b"syx-cache-bake-v1:");
    for rel in [
        "crates/syx-cache-fingerprint/src/lib.rs",
        "crates/syx-cache-fingerprint/src/lang_surface_v1.rs",
        "crates/syx-stdlib/src/registry.rs",
    ] {
        let path = root.join(rel);
        println!("cargo:rerun-if-changed={}", path.display());
        if let Ok(bytes) = fs::read(&path) {
            hasher.update(rel.as_bytes());
            hasher.update(&(bytes.len() as u64).to_le_bytes());
            hasher.update(&bytes);
        }
    }
    let tip = format!("{:x}", hasher.finalize());
    let tag = format!("syx-cache-v1:{pkg}:{rustc}:{tip}");
    println!("cargo:rustc-env=SYX_CACHE_VERSION_TAG={tag}");
}
