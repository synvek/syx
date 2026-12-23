//! G9: class-method stdlib façades must deny with S024 on the product paths.
//! Compile-time S024 skips façade bodies; runtime Host gates must still abort.

use std::io::Write;
use std::path::{Path, PathBuf};

use syx_config::PermissionGrants;
use syx_driver::{run_file_printed, run_wasm_source_printed, DriverOptions};

const RES_FH: &str = r#"
import System
class Resource {
    func open() {
        let _ = FileHandle.open("/tmp/syx-g9-class-fh", "r")
    }
}
func main() {
    Resource().open()
    print("done")
}
"#;

const RES_FW: &str = r#"
import System
class Resource {
    func w() {
        File.write("/tmp/syx-g9-class-fw.txt", "x")
    }
}
func main() {
    Resource().w()
    print("done")
}
"#;

const RES_ENV: &str = r#"
import System
class Resource {
    func n() {
        print(Env.get("HOME"))
    }
}
func main() {
    Resource().n()
    print("done")
}
"#;

const CH16_FILE: &str = r#"
import System

class File {
    let path: String
    var handle: Any? = nil
    init(path: String) { self.path = path }

    func open() { self.handle = FileHandle.open(self.path, "r") }
    func close() {
        FileHandle.close(self.handle)
        self.handle = nil
    }
    deinit { self.close() }
}

func main() {
    let f = File(path: "/tmp/x")
    f.open()
    f.close()
    print("done")
}
"#;

fn write_temp_sy(src: &str) -> PathBuf {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    f.into_temp_path().keep().expect("keep")
}

fn with_sandbox<F: FnOnce()>(jit_on: bool, grants: PermissionGrants, f: F) {
    let _serial = super::permission_lock::hold();
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    cfg.jit_tier2 = jit_on;
    cfg.permission = grants;
    syx_config::install_runtime_config(cfg);
    syx_vm::reset_jit_env_gates();
    // Process-global Cranelift entries are keyed by function name (`main`,
    // `Resource_open`). Drop them so a prior granted run cannot reuse native code
    // under a later deny, matching a fresh `syx run` process.
    syx_cranelift_jit::invalidate_jit_cache();
    syx_cranelift_jit::set_jit_host_abort(false);
    f();
    syx_config::install_runtime_config(prev);
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    syx_cranelift_jit::set_jit_host_abort(false);
}

fn deny_grants() -> PermissionGrants {
    PermissionGrants {
        sandbox: true,
        allow_net: false,
        allow_fs: false,
        allow_env: false,
        allow_process: false,
        allow_plugin: false,
    }
}

fn product_run_opts() -> DriverOptions {
    let mut opts = DriverOptions::default();
    // Product `syx run` keeps interpret snapshot bytecode (`stdlib_mir=false`).
    opts.stdlib_mir = false;
    opts
}

fn expect_file_s024(src: &str, jit_on: bool, hint: &str) {
    let path = write_temp_sy(src);
    let mut result = None;
    with_sandbox(jit_on, deny_grants(), || {
        result = Some(run_file_printed(&path, &product_run_opts()));
    });
    let _ = std::fs::remove_file(&path);
    match result.expect("run") {
        Err(e) if e.code.as_deref() == Some("S024") => {
            let msg = e.message.to_lowercase();
            assert!(
                msg.contains(hint),
                "S024 should mention {hint}: {}",
                e.message
            );
        }
        Err(e) => panic!("expected S024 ({hint}), got {e:?}"),
        Ok((code, printed)) => panic!(
            "expected S024 ({hint}) with no later print, exit={code} printed={printed:?}"
        ),
    }
}

fn expect_wasm_s024(src: &str, hint: &str) {
    let path = write_temp_sy(src);
    let mut result = None;
    with_sandbox(true, deny_grants(), || {
        result = Some(run_wasm_source_printed(
            &path,
            "main",
            &DriverOptions::default(),
        ));
    });
    let _ = std::fs::remove_file(&path);
    match result.expect("wasm run") {
        Err(e) if e.code.as_deref() == Some("S024") => {
            let msg = e.message.to_lowercase();
            assert!(
                msg.contains(hint),
                "WASM S024 should mention {hint}: {}",
                e.message
            );
        }
        Err(e) => panic!("expected WASM S024 ({hint}), got {e:?}"),
        Ok((code, printed)) => panic!(
            "expected WASM S024 ({hint}) with no later print, exit={code} printed={printed:?}"
        ),
    }
}

fn expect_granted_no_s024(src: &str, jit_on: bool, allow_fs: bool, allow_env: bool) {
    let path = write_temp_sy(src);
    let mut result = None;
    with_sandbox(
        jit_on,
        PermissionGrants {
            sandbox: true,
            allow_net: false,
            allow_fs,
            allow_env,
            allow_process: false,
            allow_plugin: false,
        },
        || {
            result = Some(run_file_printed(&path, &product_run_opts()));
        },
    );
    let _ = std::fs::remove_file(&path);
    match result.expect("granted run") {
        Ok(_) => {}
        Err(e) => assert_ne!(
            e.code.as_deref(),
            Some("S024"),
            "granted class-method façade must not S024: {e:?}"
        ),
    }
}

#[test]
fn g9_class_filehandle_open_default_jit_s024() {
    expect_file_s024(RES_FH, true, "fs");
}

#[test]
fn g9_class_file_write_default_jit_s024() {
    let target = Path::new("/tmp/syx-g9-class-fw.txt");
    let _ = std::fs::remove_file(target);
    expect_file_s024(RES_FW, true, "fs");
    assert!(
        !target.exists(),
        "unauthorized class-method File.write must not create {}",
        target.display()
    );
}

#[test]
fn g9_class_env_get_default_jit_s024() {
    expect_file_s024(RES_ENV, true, "env");
}

#[test]
fn g9_ch16_class_file_default_jit_s024() {
    expect_file_s024(CH16_FILE, true, "fs");
}

#[test]
fn g9_ch16_class_file_wasm_s024() {
    expect_wasm_s024(CH16_FILE, "fs");
}

#[test]
fn g9_class_filehandle_open_interp_s024() {
    expect_file_s024(RES_FH, false, "fs");
}

#[test]
fn g9_class_facade_granted_default_jit_ok() {
    expect_granted_no_s024(RES_FH, true, true, false);
    expect_granted_no_s024(RES_ENV, true, false, true);
}

#[test]
fn g9_class_filehandle_open_wasm_s024() {
    expect_wasm_s024(RES_FH, "fs");
}
