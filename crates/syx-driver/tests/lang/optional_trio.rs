//! P0a: optional trio behavioral nails (`??` / `!` / `?.`).
//! VM path via compile_and_run_embedded; ≠ MIR floor shape-only tests.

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

/// D3: nil coalescing with nil LHS.
#[test]
fn p0a_nil_coalesce_nil_lhs() {
    let printed = run_printed(
        r#"
func main() {
    let o: Int? = nil
    print(o ?? 5)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "5"),
        "printed={printed:?}"
    );
}

/// D3: nil coalescing with Some LHS.
#[test]
fn p0a_nil_coalesce_some_lhs() {
    let printed = run_printed(
        r#"
func main() {
    let o: Int? = 3
    print(o ?? 9)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "3"),
        "printed={printed:?}"
    );
}

/// D3: nil coalescing nested in a larger expression / print.
#[test]
fn p0a_nil_coalesce_nested_print() {
    let printed = run_printed(
        r#"
func main() {
    let a: Int? = nil
    let b: Int? = 2
    print((a ?? 1) + (b ?? 0))
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "3"),
        "printed={printed:?}"
    );
}

/// D1: force-unwrap Some.
#[test]
fn p0a_force_unwrap_some() {
    let printed = run_printed(
        r#"
func main() {
    let o: Int? = 3
    print(o!)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "3"),
        "printed={printed:?}"
    );
}

/// D1: force-unwrap nil → R007.
#[test]
fn p0a_force_unwrap_nil_r007() {
    let code = run_err_code(
        r#"
func main() {
    let o: Int? = nil
    print(o!)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("R007"), "got={code:?}");
}

/// D1: force-unwrap nested in arithmetic.
#[test]
fn p0a_force_unwrap_nested_arith() {
    let printed = run_printed(
        r#"
func main() {
    let o: Int? = 3
    print(o! + 1)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "4"),
        "printed={printed:?}"
    );
}

/// D2: optional chain on Some instance.
#[test]
fn p0a_optional_chain_some() {
    let printed = run_printed(
        r#"
class N {
    var v: Int = 5
}
func main() {
    let n: N? = N()
    print(n?.v)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "5"),
        "printed={printed:?}"
    );
}

/// D2: optional chain on nil.
#[test]
fn p0a_optional_chain_nil() {
    let printed = run_printed(
        r#"
class N {
    var v: Int = 5
}
func main() {
    let n: N? = nil
    print(n?.v)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "nil"),
        "printed={printed:?}"
    );
}

/// D2: optional chain nested in print alongside other values.
#[test]
fn p0a_optional_chain_nested() {
    let printed = run_printed(
        r#"
class N {
    var v: Int = 7
}
func main() {
    let a: N? = N()
    let b: N? = nil
    print(a?.v)
    print(b?.v)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "7"),
        "printed={printed:?}"
    );
    assert!(
        printed.iter().any(|l| l.trim() == "nil"),
        "printed={printed:?}"
    );
}
