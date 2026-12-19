//! JIT CallHost must use the same permission gate as the interpreter.
//! M16: five-domain × JIT deny/allow coverage (fs/env/net/process/plugin).

use syx_config::PermissionGrants;
use syx_driver::{compile_and_run_embedded, DriverOptions};

fn with_permission_jit_on(
    allow_fs: bool,
    allow_env: bool,
    allow_net: bool,
    allow_process: bool,
    allow_plugin: bool,
    f: impl FnOnce(),
) {
    let _serial = super::permission_lock::hold();
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    cfg.jit_tier2 = true;
    cfg.permission = PermissionGrants {
        sandbox: true,
        allow_net,
        allow_fs,
        allow_env,
        allow_process,
        allow_plugin,
    };
    syx_config::install_runtime_config(cfg);
    syx_vm::reset_jit_env_gates();
    f();
    syx_config::install_runtime_config(prev);
    syx_vm::reset_jit_env_gates();
}

#[test]
fn jit_file_write_unauthorized_s024() {
    let path = "/tmp/syx-p02-jit-pwned.txt";
    let _ = std::fs::remove_file(path);
    // Use HostFn directly so the CallHost path is exercised under JIT.
    let src = format!(
        r#"
func main() {{
    __syx_file_write("{path}", "x")
    print(__syx_file_exists("{path}"))
    return 0
}}
"#
    );
    with_permission_jit_on(
        false,
        false,
        false,
        false,
        false,
        || match compile_and_run_embedded(&src, &DriverOptions::default()) {
            Err(e) if e.code.as_deref() == Some("S024") => {}
            Err(e) => panic!("expected S024 under JIT, got: {e:?}"),
            Ok(r) => panic!(
                "expected S024 under JIT with no print after deny, ran: {:?}",
                r.printed
            ),
        },
    );
    assert!(
        !std::path::Path::new(path).exists(),
        "unauthorized JIT File.write must not create {path}"
    );
}

#[test]
fn jit_env_get_unauthorized_s024() {
    let src = r#"
func main() {
    print(__syx_env_get("HOME"))
    return 0
}
"#;
    with_permission_jit_on(
        false,
        false,
        false,
        false,
        false,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Err(e) if e.code.as_deref() == Some("S024") => {}
            Err(e) => panic!("expected S024 Env.get under JIT, got: {e:?}"),
            Ok(r) => panic!("expected S024 Env.get under JIT, ran: {:?}", r.printed),
        },
    );
}

#[test]
fn jit_file_exists_allow_fs_ok() {
    let src = r#"
func main() {
    print(__syx_file_exists("/tmp"))
    return 0
}
"#;
    // Other domains granted so prelude HostFns do not S024 (same shape as interpreter suites).
    with_permission_jit_on(
        true,
        true,
        true,
        true,
        true,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Ok(_) => {}
            Err(e) => {
                assert_ne!(
                    e.code.as_deref(),
                    Some("S024"),
                    "allow-fs must not S024 under JIT: {e:?}"
                );
            }
        },
    );
}

#[test]
fn jit_env_get_allow_env_ok() {
    let src = r#"
func main() {
    print(__syx_env_get("PATH"))
    return 0
}
"#;
    with_permission_jit_on(
        true,
        true,
        true,
        true,
        true,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Ok(_) => {}
            Err(e) => {
                assert_ne!(
                    e.code.as_deref(),
                    Some("S024"),
                    "allow-env must not S024 under JIT: {e:?}"
                );
            }
        },
    );
}

#[test]
fn jit_tcp_connect_unauthorized_s024() {
    let src = r#"
func main() {
  let h = __syx_tcp_connect("127.0.0.1", 9)
  print(h)
  return 0
}
"#;
    with_permission_jit_on(
        false,
        false,
        false,
        false,
        false,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Err(e) if e.code.as_deref() == Some("S024") => {}
            Err(e) => panic!("expected S024 net under JIT, got: {e:?}"),
            Ok(r) => panic!("expected S024 net under JIT, ran: {:?}", r.printed),
        },
    );
}

#[test]
fn jit_tcp_connect_allow_net_ok() {
    let src = r#"
func main() {
  let h = __syx_tcp_connect("127.0.0.1", 9)
  print(h)
  return 0
}
"#;
    with_permission_jit_on(
        true,
        true,
        true,
        true,
        true,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Ok(_) => {}
            Err(e) => {
                assert_ne!(
                    e.code.as_deref(),
                    Some("S024"),
                    "allow-net must not S024 under JIT: {e:?}"
                );
            }
        },
    );
}

#[test]
fn jit_process_exec_unauthorized_s024() {
    let src = r#"
func main() {
  let c = __syx_process_exec("/usr/bin/true", [])
  print(c)
  return 0
}
"#;
    with_permission_jit_on(
        false,
        false,
        false,
        false,
        false,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Err(e) if e.code.as_deref() == Some("S024") => {}
            Err(e) => panic!("expected S024 process under JIT, got: {e:?}"),
            Ok(r) => panic!("expected S024 process under JIT, ran: {:?}", r.printed),
        },
    );
}

#[test]
fn jit_process_exec_allow_process_ok() {
    let src = r#"
func main() {
  let c = __syx_process_exec("/usr/bin/true", [])
  print(c)
  return 0
}
"#;
    with_permission_jit_on(
        true,
        true,
        true,
        true,
        true,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Ok(_) => {}
            Err(e) => {
                assert_ne!(
                    e.code.as_deref(),
                    Some("S024"),
                    "allow-process must not S024 under JIT: {e:?}"
                );
            }
        },
    );
}

#[test]
fn jit_plugin_echo_unauthorized_s024() {
    syx_host_plugin::register_echo_plugin_in_process();
    let src = r#"
func main() {
  let s = __syx_plugin_echo_echo("hi")
  print(s)
  return 0
}
"#;
    with_permission_jit_on(
        false,
        false,
        false,
        false,
        false,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Err(e) if e.code.as_deref() == Some("S024") => {}
            Err(e) => panic!("expected S024 plugin under JIT, got: {e:?}"),
            Ok(r) => panic!("expected S024 plugin under JIT, ran: {:?}", r.printed),
        },
    );
}

#[test]
fn jit_plugin_echo_allow_plugin_ok() {
    syx_host_plugin::register_echo_plugin_in_process();
    let src = r#"
func main() {
  let s = __syx_plugin_echo_echo("hi")
  print(s)
  return 0
}
"#;
    with_permission_jit_on(
        true,
        true,
        true,
        true,
        true,
        || match compile_and_run_embedded(src, &DriverOptions::default()) {
            Ok(_) => {}
            Err(e) => {
                assert_ne!(
                    e.code.as_deref(),
                    Some("S024"),
                    "allow-plugin must not S024 under JIT: {e:?}"
                );
            }
        },
    );
}
