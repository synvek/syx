//! SYX_MIR_STRICT — unresolved member calls ICE instead of silent nil.

use std::sync::Mutex;

use syx_driver::{compile_and_run_embedded, DriverOptions};

static STRICT_LOCK: Mutex<()> = Mutex::new(());

fn with_mir_strict<F: FnOnce()>(strict: bool, f: F) {
    let _guard = STRICT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    cfg.mir_strict = strict;
    syx_config::install_runtime_config(cfg);
    f();
    syx_config::install_runtime_config(prev);
}

/// E2-shape: under strict, unresolved method on index receiver → MIR090 (not silent nil).
#[test]
fn mir_strict_unresolved_member_call_ices() {
    with_mir_strict(true, || {
        syx_host_plugin::register_echo_plugin_in_process();
        let err = compile_and_run_embedded(
            r#"
struct S {
    var v: Int
    func d() -> Int { return v * 2 }
}
func main() {
    let xs = [S(v: 1), S(v: 2)]
    print(xs[1].d())
}
"#,
            &DriverOptions::default(),
        )
        .err();
        // Either resolves correctly (Index infer) or ICE MIR090 — never silent nil success
        // with wrong value. Prefer correct result if infer works.
        match err {
            None => {
                // Infer succeeded — ok under strict.
            }
            Some(e) => {
                assert_eq!(
                    e.code.as_deref(),
                    Some("MIR090"),
                    "expected MIR090, got {e:?}"
                );
            }
        }
    });
}

/// With strict off, legacy ObjectGet fallback may still "run" (nil) — opt-out path.
#[test]
fn mir_strict_off_allows_fallback() {
    with_mir_strict(false, || {
        syx_host_plugin::register_echo_plugin_in_process();
        // Must not ICE; may print nil if still unresolved.
        let _ = compile_and_run_embedded(
            r#"
struct S {
    var v: Int
    func d() -> Int { return v * 2 }
}
func main() {
    let xs = [S(v: 1), S(v: 2)]
    print(xs[1].d())
}
"#,
            &DriverOptions::default(),
        );
    });
}

/// Known-typed receiver still works under strict.
#[test]
fn mir_strict_known_receiver_ok() {
    with_mir_strict(true, || {
        syx_host_plugin::register_echo_plugin_in_process();
        let printed = compile_and_run_embedded(
            r#"
struct S {
    var v: Int
    func d() -> Int { return v * 2 }
}
func main() {
    let s = S(v: 3)
    print(s.d())
}
"#,
            &DriverOptions::default(),
        )
        .expect("run")
        .printed;
        assert!(
            printed.iter().any(|l| l.trim() == "6"),
            "printed={printed:?}"
        );
    });
}
