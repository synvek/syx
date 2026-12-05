//! P0b2 D5: generic data class / struct memberwise ctor instantiation.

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
fn p0b2_box_labeled_ctor_ok() {
    let printed = run_printed(
        r#"
data class Box<T>(value: T)
func main() {
    let b = Box(value: 3)
    print(b.value)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "3"),
        "printed={printed:?}"
    );
}

#[test]
fn p0b2_pair_two_params_ok() {
    let printed = run_printed(
        r#"
data class Pair<A, B>(first: A, second: B)
func main() {
    let p = Pair(first: 1, second: "a")
    print(p.first)
    print(p.second)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "1"),
        "printed={printed:?}"
    );
    assert!(
        printed.iter().any(|l| l.trim() == "a"),
        "printed={printed:?}"
    );
}

#[test]
fn p0b2_box_wrong_field_still_s004() {
    // After Instantiation, a second conflicting use is hard; force mismatch via
    // annotated sink that cannot accept the instantiated field type.
    let code = run_err_code(
        r#"
data class Box<T>(value: T)
func main() {
    let b = Box(value: 1)
    let s: String = b.value
    print(s)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}
