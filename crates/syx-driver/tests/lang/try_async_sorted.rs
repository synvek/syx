//! try? (E5), async main await (E6), sorted(by:) (E7).

use std::io::Write;

fn run(src: &str) -> (i32, Vec<String>) {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    let path = f.into_temp_path().keep().expect("keep");
    let (code, printed) =
        syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default()).expect("run");
    let _ = std::fs::remove_file(&path);
    (code, printed)
}

#[test]
fn e5_try_question_marks_nil_on_throw() {
    let (code, printed) = run(
        r#"
func throwsVal() throws -> Int {
    throw "nope"
}
func main() {
    print(try? throwsVal())
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    assert!(printed.iter().any(|l| l.trim() == "nil"), "{printed:?}");
}

#[test]
fn e5_try_question_marks_value_on_success() {
    let (code, printed) = run(
        r#"
func okVal() throws -> Int {
    return 7
}
func main() {
    print(try? okVal())
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    assert!(printed.iter().any(|l| l.trim() == "7"), "{printed:?}");
}

#[test]
fn e5_try_question_marks_nested_nil() {
    let (code, printed) = run(
        r#"
func fail() throws -> Int { throw "x" }
func wrap() throws -> Int { return try fail() }
func main() {
    print(try? wrap())
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    assert!(printed.iter().any(|l| l.trim() == "nil"), "{printed:?}");
}

#[test]
fn e6_async_main_await_prints_value() {
    let (code, printed) = run(
        r#"
func f() async -> Int {
    return 5
}
func main() async {
    print(await f())
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    assert!(
        printed.iter().any(|l| l.trim() == "5"),
        "expected 5, got {printed:?}"
    );
}

#[test]
fn e6_async_main_await_binds_let() {
    let (code, printed) = run(
        r#"
func f() async -> Int { return 9 }
func main() async {
    let v = await f()
    print(v)
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    assert!(printed.iter().any(|l| l.trim() == "9"), "{printed:?}");
}

#[test]
fn e6_async_main_await_twice() {
    let (code, printed) = run(
        r#"
func f() async -> Int { return 3 }
func main() async {
    print(await f())
    print(await f())
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    let fives: Vec<_> = printed.iter().filter(|l| l.trim() == "3").collect();
    assert!(fives.len() >= 2, "{printed:?}");
}

#[test]
fn e7_sorted_by_ascending() {
    let (code, printed) = run(
        r#"
func main() {
    print([3, 1, 2].sorted(by: { $0 < $1 }))
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    let out = printed.join("\n");
    assert!(!out.contains("closure"), "must not return closure: {printed:?}");
    assert!(
        printed.iter().any(|l| l.contains("[1, 2, 3]")),
        "expected ascending [1, 2, 3], got {printed:?}"
    );
}

#[test]
fn e7_sorted_by_descending() {
    let (code, printed) = run(
        r#"
func main() {
    print([3, 1, 2].sorted(by: { $0 > $1 }))
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    let out = printed.join("\n");
    assert!(!out.contains("closure"), "must not return closure: {printed:?}");
    assert!(
        printed.iter().any(|l| l.contains("[3, 2, 1]")),
        "expected descending [3, 2, 1], got {printed:?}"
    );
}

#[test]
fn e7_sorted_default_ascending() {
    let (code, printed) = run(
        r#"
func main() {
    print([3, 1, 2].sorted())
}
"#,
    );
    assert_eq!(code, 0, "{printed:?}");
    assert!(
        printed.iter().any(|l| l.contains("[1, 2, 3]")),
        "expected [1, 2, 3], got {printed:?}"
    );
}
