//! E1: permission S024 at user call sites (compile + runtime via façades).

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use syx_config::PermissionGrants;
use syx_driver::{compile_and_run_embedded, run_file_printed, DriverOptions};

static PERMISSION_LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy)]
struct Grants {
    sandbox: bool,
    allow_net: bool,
    allow_fs: bool,
    allow_env: bool,
    allow_process: bool,
    allow_plugin: bool,
}

fn with_permission<F: FnOnce()>(grants: Grants, f: F) {
    let _guard = PERMISSION_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    cfg.permission = PermissionGrants {
        sandbox: grants.sandbox,
        allow_net: grants.allow_net,
        allow_fs: grants.allow_fs,
        allow_env: grants.allow_env,
        allow_process: grants.allow_process,
        allow_plugin: grants.allow_plugin,
    };
    syx_config::install_runtime_config(cfg);
    f();
    syx_config::install_runtime_config(prev);
}

fn deny_all() -> Grants {
    Grants {
        sandbox: true,
        allow_net: false,
        allow_fs: false,
        allow_env: false,
        allow_process: false,
        allow_plugin: false,
    }
}

fn write_temp_sy(src: &str) -> PathBuf {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    f.into_temp_path().keep().expect("keep")
}

fn run_linked_src(
    src: &str,
    grants: Grants,
) -> Result<(i32, Vec<String>), syx_diagnostics::SyxDiagnostic> {
    syx_host_plugin::register_echo_plugin_in_process();
    let path = write_temp_sy(src);
    let mut out = None;
    with_permission(grants, || {
        out = Some(run_file_printed(&path, &DriverOptions::default()));
    });
    let _ = std::fs::remove_file(&path);
    out.expect("permission hook must run linked source")
}

fn expect_s024_runtime(src: &str, grants: Grants, hint: &str) {
    match run_linked_src(src, grants) {
        Err(e) if e.code.as_deref() == Some("S024") => {
            let msg = e.message.to_lowercase();
            assert!(
                msg.contains(hint),
                "S024 should mention {hint}: {}",
                e.message
            );
        }
        Err(e) => panic!("expected runtime S024 ({hint}), got {e:?}"),
        Ok((code, printed)) => {
            panic!("expected runtime S024 ({hint}), exit={code} printed={printed:?}")
        }
    }
}

fn expect_runtime_ok(src: &str, grants: Grants) {
    match run_linked_src(src, grants) {
        Ok((code, printed)) => {
            assert_eq!(code, 0, "printed={printed:?}");
            assert!(printed.iter().any(|l| l.trim() == "1"), "{printed:?}");
        }
        Err(e) => assert_ne!(
            e.code.as_deref(),
            Some("S024"),
            "must not S024: {e:?}"
        ),
    }
}

#[test]
fn p0c_d10_import_sync_empty_main_ok() {
    syx_host_plugin::register_echo_plugin_in_process();
    with_permission(deny_all(), || {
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
fn p0e1_user_env_get_runtime_denied_without_grant() {
    expect_s024_runtime(
        r#"
import System
func main() {
    print(Env.get("PATH"))
}
"#,
        deny_all(),
        "env",
    );
}

#[test]
fn p0e1_user_env_get_runtime_allowed_with_grant() {
    expect_runtime_ok(
        r#"
import System
func main() {
    let _ = Env.get("PATH")
    print(1)
}
"#,
        Grants {
            allow_env: true,
            ..deny_all()
        },
    );
}

#[test]
fn p0e1_user_file_write_runtime_denied_without_grant() {
    expect_s024_runtime(
        r#"
import System
func main() {
    File.write("/tmp/syx-p0e1-fw.sy", "x")
    print(1)
}
"#,
        deny_all(),
        "fs",
    );
}

#[test]
fn p0e1_user_file_write_runtime_allowed_with_grant() {
    expect_runtime_ok(
        r#"
import System
func main() {
    File.write("/tmp/syx-p0e1-fw.sy", "x")
    print(1)
}
"#,
        Grants {
            allow_fs: true,
            ..deny_all()
        },
    );
}

#[test]
fn p0e1_user_dns_resolve_runtime_denied_without_grant() {
    expect_s024_runtime(
        r#"
import Networking
func main() {
    print(Dns.resolve("localhost"))
}
"#,
        deny_all(),
        "net",
    );
}

#[test]
fn p0e1_user_dns_resolve_runtime_allowed_with_grant() {
    expect_runtime_ok(
        r#"
import Networking
func main() {
    let _ = Dns.resolve("localhost")
    print(1)
}
"#,
        Grants {
            allow_net: true,
            ..deny_all()
        },
    );
}

#[test]
fn p0e1_user_process_exec_runtime_denied_without_grant() {
    expect_s024_runtime(
        r#"
import System
func main() {
    print(Process.exec("/bin/true", []))
}
"#,
        deny_all(),
        "process",
    );
}

#[test]
fn p0e1_user_process_spawn_runtime_allowed_with_grant() {
    expect_runtime_ok(
        r#"
import System
func main() {
    let _ = Process.spawn("/bin/true", [])
    print(1)
}
"#,
        Grants {
            allow_process: true,
            ..deny_all()
        },
    );
}

#[test]
fn p0e1_user_plugin_runtime_denied_without_grant() {
    expect_s024_runtime(
        r#"
func main() {
    print(__syx_plugin_echo_echo("hi"))
}
"#,
        deny_all(),
        "plugin",
    );
}

#[test]
fn p0e1_user_plugin_runtime_allowed_with_grant() {
    match run_linked_src(
        r#"
func main() {
    print(__syx_plugin_echo_echo("hi"))
}
"#,
        Grants {
            allow_plugin: true,
            ..deny_all()
        },
    ) {
        Ok((code, printed)) => {
            assert_eq!(code, 0);
            assert!(printed.iter().any(|l| l.contains("hi")), "{printed:?}");
        }
        Err(e) => panic!("allow-plugin must run: {e:?}"),
    }
}

#[test]
fn p0c_d10_user_env_host_still_s024() {
    syx_host_plugin::register_echo_plugin_in_process();
    with_permission(deny_all(), || {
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
    with_permission(
        Grants {
            allow_env: true,
            ..deny_all()
        },
        || {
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
        },
    );
}