//! `_ = expr` evaluates `expr` for side effects and does not bind `_`.

use syx_driver::{compile_and_run_embedded, DriverOptions};

fn run_printed(src: &str) -> Vec<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &DriverOptions::default())
        .unwrap_or_else(|e| {
            panic!(
                "expected Ok, got {}:{}",
                e.code.as_deref().unwrap_or("?"),
                e.message
            )
        })
        .printed
}

fn run_err_code(src: &str) -> Option<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &DriverOptions::default())
        .err()
        .and_then(|e| e.code)
}

/// Call runs; its return value is dropped and is not stored in `_` or `n`.
#[test]
fn discard_assign_runs_call_and_drops_result() {
    let printed = run_printed(
        r#"
var n = 0
func tick() -> Int {
    n = n + 1
    print("side")
    return 9
}
func main() {
    _ = tick()
    print(n)
}
"#,
    );
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        vec!["side", "1"],
        "printed={printed:?}"
    );
}

/// A void call still runs when discarded.
#[test]
fn discard_assign_runs_void_call() {
    let printed = run_printed(
        r#"
func ping() { print("p") }
func main() {
    _ = ping()
}
"#,
    );
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        vec!["p"],
        "printed={printed:?}"
    );
}

/// Discard does not introduce a variable named `_`.
#[test]
fn discard_assign_does_not_bind_wildcard() {
    let code = run_err_code(
        r#"
func main() {
    _ = 1
    print(_)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S002"), "got={code:?}");
}

/// Discard does not write an existing binding named `_`.
#[test]
fn discard_assign_does_not_store_existing_wildcard() {
    let printed = run_printed(
        r#"
func main() {
    let _ = 1
    _ = 2
    print(_)
}
"#,
    );
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        vec!["1"],
        "printed={printed:?}"
    );
}
