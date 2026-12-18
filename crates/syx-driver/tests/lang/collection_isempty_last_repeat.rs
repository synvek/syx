//! Array/Set/Dictionary `.isEmpty`, Array `.last` / `.reversed()`, String `.repeat`.

use std::io::Write;

fn write_temp(src: &str) -> std::path::PathBuf {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    f.into_temp_path().keep().expect("keep")
}

fn run_lines(src: &str) -> Vec<String> {
    let path = write_temp(src);
    let (code, printed) =
        syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default())
            .unwrap_or_else(|e| panic!("run failed: {e}"));
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    let _ = std::fs::remove_file(&path);
    printed.into_iter().map(|s| s.trim().to_string()).collect()
}

#[test]
fn array_isempty_last_and_reversed() {
    let lines = run_lines(
        r#"
func main() {
    let a: Array<Int> = [1, 2, 3]
    print(a.isEmpty)
    print(a.first)
    print(a.last)
    let empty: Array<Int> = []
    print(empty.isEmpty)
    print(empty.first)
    print(empty.last)
    let rev = a.reversed()
    print(rev)
    print(a[0])
}
"#,
    );
    assert_eq!(
        lines,
        ["false", "1", "3", "true", "nil", "nil", "[3, 2, 1]", "1"]
    );
}

#[test]
fn set_and_dict_isempty() {
    let lines = run_lines(
        r#"
func main() {
    let empty: Set<Int> = []
    print(empty.isEmpty)
    let s: Set<Int> = [1, 1, 2]
    print(s.isEmpty)
    var d: Dictionary<String, Int> = [:]
    print(d.isEmpty)
    d["a"] = 1
    print(d.isEmpty)
}
"#,
    );
    assert_eq!(lines, ["true", "false", "true", "false"]);
}

#[test]
fn string_repeat_instance() {
    let lines = run_lines(
        r#"
func main() {
    print("ab".repeat(3))
    print("ab".repeat(0))
    print("ab".repeat(1))
    print("x".repeat(-1))
}
"#,
    );
    assert_eq!(lines, ["ababab", "", "ab", ""]);
}
