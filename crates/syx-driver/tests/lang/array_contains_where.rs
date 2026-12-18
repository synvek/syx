//! Array.contains(where:) — true if any element satisfies the predicate.
//! Interpreter (`SYX_JIT_TIER2` default off). Does not re-enable JIT.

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
fn array_contains_where_any_match() {
    let lines = run_lines(
        r#"
func main() {
    let xs: Array<Int> = [1, 2, 3, 4]
    print(xs.contains(where: { $0 > 3 }))
    print(xs.contains(where: { $0 > 9 }))
    print(xs.contains(2))
    print(xs)
    let empty: Array<Int> = []
    print(empty.contains(where: { $0 > 0 }))
    let words = ["no", "yes"]
    print(words.contains(where: { $0 == "yes" }))
}
"#,
    );
    assert_eq!(
        lines,
        ["true", "false", "true", "[1, 2, 3, 4]", "false", "true"]
    );
}

#[test]
fn array_contains_where_stops_at_first_match() {
    let lines = run_lines(
        r#"
func main() {
    var n = 0
    let hit = [1, 2, 3].contains(where: {
        n = n + 1
        return $0 == 2
    })
    print(hit)
    print(n)
}
"#,
    );
    assert_eq!(lines, ["true", "2"]);
}
