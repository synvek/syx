//! P0b D6: closure literals assignable to Closure params / returns (Unknown sink carve-out).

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

#[test]
fn p0b_closure_as_arg_ok() {
    let printed = run_printed(
        r#"
func apply(_ x: Int, f: (Int) -> Int) -> Int {
    return f(x)
}
func main() {
    print(apply(2, f: { $0 * 3 }))
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "6"),
        "printed={printed:?}"
    );
}

#[test]
fn p0b_closure_as_return_ok() {
    let printed = run_printed(
        r#"
func mk() -> (Int) -> Int {
    return { x in x + 1 }
}
func main() {
    let f = mk()
    print(f(2))
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "3"),
        "printed={printed:?}"
    );
}

#[test]
fn p0b_untyped_param_to_int_still_s004() {
    let code = run_err_code(
        r#"
func wrap(_ v) -> Int { return v }
func main() { print(wrap(1)) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}
