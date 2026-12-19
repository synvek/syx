//! Array.allSatisfy — true if every element satisfies the predicate (empty → true).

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

fn run_lines_no_jit(src: &str) -> Vec<String> {
    let path = write_temp(src);
    let prev = std::env::var("SYX_JIT_TIER2").ok();
    std::env::set_var("SYX_JIT_TIER2", "0");
    let (code, printed) =
        syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default())
            .unwrap_or_else(|e| panic!("run failed: {e}"));
    match prev {
        Some(v) => std::env::set_var("SYX_JIT_TIER2", v),
        None => std::env::remove_var("SYX_JIT_TIER2"),
    }
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    let _ = std::fs::remove_file(&path);
    printed.into_iter().map(|s| s.trim().to_string()).collect()
}

const SRC: &str = r#"
func main() {
    let xs: Array<Int> = [1, 2, 3]
    print(xs.allSatisfy({ $0 > 0 }))
    print(xs.allSatisfy({ $0 > 2 }))
    let empty: Array<Int> = []
    print(empty.allSatisfy({ $0 > 0 }))
    print(xs)
}
"#;

#[test]
fn array_all_satisfy_default_path() {
    assert_eq!(run_lines(SRC), ["true", "false", "true", "[1, 2, 3]"]);
}

#[test]
fn array_all_satisfy_interpreter() {
    assert_eq!(
        run_lines_no_jit(SRC),
        ["true", "false", "true", "[1, 2, 3]"]
    );
}

#[test]
fn array_all_satisfy_stops_at_first_false() {
    let lines = run_lines(
        r#"
func main() {
    var n = 0
    let ok = [1, 2, 3].allSatisfy({
        n = n + 1
        return $0 < 2
    })
    print(ok)
    print(n)
}
"#,
    );
    assert_eq!(lines, ["false", "2"]);
}
