//! E11 for-in scope, E12 struct computed memberwise, E8 Result.isOk.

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

/// E11: two `for i in …` in the same function must not S001.
#[test]
fn e11_for_in_reuse_loop_var() {
    let printed = run_printed(
        r#"
func main() {
    for i in 0..<2 { print(i) }
    for i in 0..<1 { print(i) }
}
"#,
    );
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        vec!["0", "1", "0"],
        "printed={printed:?}"
    );
}

/// E11: nested for with same name in inner scope is fine.
#[test]
fn e11_for_in_nested_ok() {
    let printed = run_printed(
        r#"
func main() {
    for i in 0..<1 {
        for i in 0..<1 { print(i) }
    }
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "0"),
        "printed={printed:?}"
    );
}

/// E11: after for-in, the loop name must not leak into outer scope.
#[test]
fn e11_for_in_binding_does_not_leak() {
    let code = run_err_code(
        r#"
func main() {
    for i in 0..<1 { print(i) }
    print(i)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S002"), "got={code:?}");
}

/// E12: struct computed property is not a memberwise ctor argument.
#[test]
fn e12_struct_computed_not_memberwise_arg() {
    let printed = run_printed(
        r#"
struct R {
    var w: Int
    var area: Int {
        get { return w * 2 }
    }
}
func main() { print(R(w: 3).area) }
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "6"),
        "printed={printed:?}"
    );
}

/// E12: two stored fields still require both labels.
#[test]
fn e12_struct_stored_fields_still_arity() {
    let code = run_err_code(
        r#"
struct P {
    var x: Int
    var y: Int
}
func main() { print(P(x: 1)) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S061"), "got={code:?}");
}

/// E12: class computed property path remains usable (control).
#[test]
fn e12_class_computed_control() {
    let printed = run_printed(
        r#"
class C {
    var w: Int
    init(w: Int) { self.w = w }
    var area: Int {
        get { return w * 2 }
    }
}
func main() { print(C(w: 4).area) }
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "8"),
        "printed={printed:?}"
    );
}

/// E8: Result.isOk / isErr return Bool, not the payload (host CallHost path).
#[test]
fn e8_result_is_ok_is_err_bool() {
    let printed = run_printed(
        r#"
func main() {
    print(__syx_result_is_ok(__syx_result_ok("x")))
    print(__syx_result_is_err(__syx_result_ok("x")))
}
"#,
    );
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert!(
        lines.iter().any(|l| *l == "true") && lines.iter().any(|l| *l == "false"),
        "printed={printed:?}"
    );
}

/// E8: err payload path.
#[test]
fn e8_result_is_err_on_err() {
    let printed = run_printed(
        r#"
func main() {
    print(__syx_result_is_ok(__syx_result_err("boom")))
    print(__syx_result_is_err(__syx_result_err("boom")))
}
"#,
    );
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|l| **l == "false" || **l == "true")
            .count(),
        2,
        "printed={printed:?}"
    );
    assert!(
        lines.contains(&"false") && lines.contains(&"true"),
        "printed={printed:?}"
    );
}

/// E8: tutorial/17 resultDemo shape — four true (via CallHost).
#[test]
fn e8_result_demo_four_true() {
    let printed = run_printed(
        r#"
func main() {
    print(__syx_result_is_ok(__syx_result_ok("ok")))
    print(__syx_result_is_err(__syx_result_err("div by zero")))
    print(__syx_result_is_ok(__syx_result_ok("hello")))
    print(__syx_result_is_err(__syx_result_err("boom")))
}
"#,
    );
    let bools: Vec<&str> = printed
        .iter()
        .map(|s| s.trim())
        .filter(|s| *s == "true" || *s == "false")
        .collect();
    assert_eq!(
        bools,
        vec!["true", "true", "true", "true"],
        "printed={printed:?}"
    );
}
