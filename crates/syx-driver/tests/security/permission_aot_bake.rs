//! Native AOT bakes build-time PermissionGrants into the binary.
//! `./app` must not require SYX_PERMISSION_SANDBOX / SYX_ALLOW_* to match `syx build` flags.

use std::fs;
use std::process::Command;

use syx_config::PermissionGrants;
use syx_driver::{build_native_executable, BuildProfile, DriverOptions};

fn with_permission<F: FnOnce()>(grants: PermissionGrants, f: F) {
    let _serial = super::permission_lock::hold();
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    cfg.permission = grants;
    syx_config::install_runtime_config(cfg);
    f();
    syx_config::install_runtime_config(prev);
}

fn build_and_run_cleared_env(label: &str, src: &str) -> Option<(i32, String, String)> {
    if !cfg!(feature = "full-native") {
        eprintln!("skip AOT permission bake ({label}): no full-native");
        return None;
    }
    std::env::set_var("SYX_NATIVE_STRICT", "1");
    std::env::remove_var("SYX_NATIVE_C_STUB");
    std::env::set_var("SYX_NATIVE_FORCE", "1");
    let dir = std::env::temp_dir().join(format!(
        "syx_aot_perm_{label}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("main.sy"), src).unwrap();
    fs::write(dir.join("syx.toml"), "name = \"app\"\nmain = \"main.sy\"\n").unwrap();
    let exe = dir.join("app");
    // Release profile matches `scripts/build_native_shake_libs.sh` default archive layout.
    let mut opts = DriverOptions::default();
    opts.build_profile = BuildProfile::Release;
    match build_native_executable(&dir, &opts, &exe) {
        Ok(_) => {}
        Err(e) => {
            let msg = format!("{e}");
            let _ = fs::remove_dir_all(&dir);
            if msg.contains("L006")
                || msg.contains("full-native")
                || msg.contains("N001")
                || msg.contains("libsyx_rt")
            {
                eprintln!("skip AOT permission bake ({label}): {msg}");
                return None;
            }
            panic!("native build failed ({label}): {e}");
        }
    }
    // Child must not inherit build-host permission env — bake must be enough.
    let output = Command::new(&exe)
        .env_remove("SYX_PERMISSION_SANDBOX")
        .env_remove("SYX_ALLOW_NET")
        .env_remove("SYX_ALLOW_FS")
        .env_remove("SYX_ALLOW_ENV")
        .env_remove("SYX_ALLOW_PROCESS")
        .env_remove("SYX_ALLOW_PLUGIN")
        .output()
        .expect("run aot exe");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let code = output.status.code().unwrap_or(1);
    let _ = fs::remove_dir_all(&dir);
    std::env::remove_var("SYX_NATIVE_FORCE");
    Some((code, stdout, stderr))
}

const ENV_GET_SRC: &str = r#"
func main() {
  let s = __syx_env_get("PATH")
  print(s)
  return 0
}
"#;

#[test]
fn aot_bake_no_permission_sandbox_runs_without_env() {
    with_permission(
        PermissionGrants {
            sandbox: false,
            allow_net: false,
            allow_fs: false,
            allow_env: false,
            allow_process: false,
            allow_plugin: false,
        },
        || {
            let Some((code, stdout, stderr)) =
                build_and_run_cleared_env("opt_out", ENV_GET_SRC)
            else {
                return;
            };
            assert!(
                !stderr.contains("S024") && !stdout.contains("S024"),
                "baked opt-out must not S024 without env: stdout={stdout} stderr={stderr}"
            );
            assert_eq!(
                code, 0,
                "baked opt-out AOT exit {code}: stdout={stdout} stderr={stderr}"
            );
        },
    );
}

#[test]
fn aot_bake_allow_env_runs_without_env_var() {
    with_permission(
        PermissionGrants {
            sandbox: true,
            allow_net: false,
            allow_fs: false,
            allow_env: true,
            allow_process: false,
            allow_plugin: false,
        },
        || {
            let Some((code, stdout, stderr)) =
                build_and_run_cleared_env("allow_env", ENV_GET_SRC)
            else {
                return;
            };
            assert!(
                !stderr.contains("S024") && !stdout.contains("S024"),
                "baked allow_env must not S024 without SYX_ALLOW_ENV: stdout={stdout} stderr={stderr}"
            );
            assert_eq!(
                code, 0,
                "baked allow_env AOT exit {code}: stdout={stdout} stderr={stderr}"
            );
        },
    );
}

#[test]
fn aot_bake_sandbox_on_without_grants_still_s024() {
    with_permission(
        PermissionGrants {
            sandbox: true,
            allow_net: false,
            allow_fs: false,
            allow_env: false,
            allow_process: false,
            allow_plugin: false,
        },
        || {
            // Compile must already fail S024 — so build should not succeed.
            // Use a print-only program for the build, then we only assert mask encode via
            // a separate compile-time path: here verify build of ENV_GET fails at semantic.
            match syx_driver::compile_and_run_embedded(ENV_GET_SRC, &DriverOptions::default()) {
                Err(e) if e.code.as_deref() == Some("S024") => {}
                Err(e) => panic!("expected S024 for ungated env, got: {e:?}"),
                Ok(r) => panic!("expected S024 for ungated env, ran: {:?}", r.printed),
            }
        },
    );
}
