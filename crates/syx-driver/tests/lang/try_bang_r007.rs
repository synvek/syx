//! Chapter 17: `try!` failure is R007; `try?` / postfix `?` stay nil-on-failure.

use syx_driver::{compile_and_run_embedded, DriverOptions};

fn opts() -> DriverOptions {
    DriverOptions::default()
}

fn run_ok(src: &str) -> Vec<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &opts())
        .unwrap_or_else(|e| {
            panic!(
                "expected Ok, got {}:{}",
                e.code.as_deref().unwrap_or("?"),
                e.message
            )
        })
        .printed
}

fn run_err(src: &str) -> syx_diagnostics::SyxDiagnostic {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &opts()).expect_err("try! failure")
}

#[test]
fn try_bang_success_prints_value() {
    let printed = run_ok(
        r#"
func ok() throws -> Int { return 7 }
func main() { print(try! ok()) }
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "7"),
        "printed={printed:?}"
    );
}

#[test]
fn try_bang_failure_is_r007() {
    let err = run_err(
        r#"
func boom() throws -> Int { throw "x" }
func main() {
    print(try! boom())
    print("after")
}
"#,
    );
    assert_eq!(err.code.as_deref(), Some("R007"), "err={err:?}");
}

#[test]
fn try_bang_failure_omitted_main_is_r007() {
    let err = run_err(
        r#"
func boom() throws -> Int { throw "x" }
print(try! boom())
print("after")
"#,
    );
    assert_eq!(err.code.as_deref(), Some("R007"), "err={err:?}");
}

#[test]
fn try_bang_failure_let_binding_is_r007() {
    let err = run_err(
        r#"
func boom() throws -> Int { throw "x" }
func main() {
    let x: Int = try! boom()
    print(x)
    print("after")
}
"#,
    );
    assert_eq!(err.code.as_deref(), Some("R007"), "err={err:?}");
}

#[test]
fn try_bang_failure_is_not_caught_by_do() {
    let err = run_err(
        r#"
func boom() throws -> Int { throw "x" }
func main() {
    do { print(try! boom()) } catch (e) { print("caught") }
    print("after")
}
"#,
    );
    assert_eq!(err.code.as_deref(), Some("R007"), "err={err:?}");
}

#[test]
fn try_question_failure_still_nil() {
    let printed = run_ok(
        r#"
func boom() throws -> Int { throw "x" }
func main() {
    print(try? boom())
    print("after")
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "nil"),
        "printed={printed:?}"
    );
    assert!(
        printed.iter().any(|l| l.trim() == "after"),
        "printed={printed:?}"
    );
}

#[test]
fn postfix_question_failure_still_nil() {
    let printed = run_ok(
        r#"
func boom() throws -> Int { throw "x" }
func main() {
    print(boom()?)
    print("after")
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "nil"),
        "printed={printed:?}"
    );
    assert!(
        printed.iter().any(|l| l.trim() == "after"),
        "printed={printed:?}"
    );
}
