//! P0b D4: data class memberwise init requires field labels (Same), like struct / book.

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
fn p0b_dataclass_labeled_init_ok() {
    let printed = run_printed(
        r#"
data class P(x: Int, y: Int)
func main() {
    let p = P(x: 1, y: 2)
    print(p.x)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "1"),
        "printed={printed:?}"
    );
}

#[test]
fn p0b_dataclass_positional_init_s042() {
    let code = run_err_code(
        r#"
data class P(x: Int, y: Int)
func main() {
    let p = P(1, 2)
    print(p.x)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S042"), "got={code:?}");
}

#[test]
fn p0b_dataclass_wrong_label_s042() {
    let code = run_err_code(
        r#"
data class P(x: Int, y: Int)
func main() {
    let p = P(a: 1, y: 2)
    print(p.x)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S042"), "got={code:?}");
}

#[test]
fn p0b_dataclass_explicit_underscore_rejects_label() {
    // Explicit `_` params stay Omitted; labeled args must S042.
    let code = run_err_code(
        r#"
func f(_ x: Int) { print(x) }
func main() { f(x: 1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S042"), "got={code:?}");
}
