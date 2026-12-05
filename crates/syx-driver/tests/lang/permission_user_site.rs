//! P0c D10: permission S024 at user call sites; stdlib façades exempt.

use std::sync::Mutex;

use syx_config::PermissionGrants;
use syx_driver::{compile_and_run_embedded, DriverOptions};

static PERMISSION_LOCK: Mutex<()> = Mutex::new(());

fn with_permission<F: FnOnce()>(sandbox: bool, allow_env: bool, f: F) {
    let _guard = PERMISSION_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    cfg.permission = PermissionGrants {
        sandbox,
        allow_net: false,
        allow_fs: false,
        allow_env,
        allow_process: false,
        allow_plugin: false,
    };
    syx_config::install_runtime_config(cfg);
    f();
    syx_config::install_runtime_config(prev);
}

#[test]
fn p0c_d10_import_sync_empty_main_ok() {
    syx_host_plugin::register_echo_plugin_in_process();
    with_permission(true, false, || {
        let printed = compile_and_run_embedded(
            r#"
import Synchronization
func main() {
    print(1)
}
"#,
            &DriverOptions::default(),
        )
        .expect("empty sync import must not S024")
        .printed;
        assert!(
            printed.iter().any(|l| l.trim() == "1"),
            "printed={printed:?}"
        );
    });
}

#[test]
fn p0c_d10_user_env_host_still_s024() {
    syx_host_plugin::register_echo_plugin_in_process();
    with_permission(true, false, || {
        match compile_and_run_embedded(
            r#"
func main() {
    print(__syx_env_get("PATH"))
}
"#,
            &DriverOptions::default(),
        ) {
            Err(e) if e.code.as_deref() == Some("S024") => {
                assert!(
                    e.message.contains("env") || e.message.contains("allow-env"),
                    "msg={}",
                    e.message
                );
                if let Some((file, _, _)) = e.location() {
                    assert!(
                        !file.contains("packages/"),
                        "S024 span must not point into packages/: {file}"
                    );
                }
            }
            Err(e) => panic!("expected S024, got {e:?}"),
            Ok(r) => panic!("expected S024, ran {:?}", r.printed),
        }
    });
}

#[test]
fn p0c_d10_allow_env_grants_user_env() {
    syx_host_plugin::register_echo_plugin_in_process();
    with_permission(true, true, || {
        let result = compile_and_run_embedded(
            r#"
func main() {
    let _ = __syx_env_get("PATH")
    print(1)
}
"#,
            &DriverOptions::default(),
        );
        match result {
            Ok(r) => assert!(r.printed.iter().any(|l| l.trim() == "1")),
            Err(e) => assert_ne!(
                e.code.as_deref(),
                Some("S024"),
                "allow_env must not S024: {e:?}"
            ),
        }
    });
}
