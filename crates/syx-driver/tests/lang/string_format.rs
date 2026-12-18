//! M19: `String(format:)` narrow subset (`%@` / `%d`/`%i` / `%%`).

use std::io::Write;

fn write_temp(src: &str) -> std::path::PathBuf {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    f.into_temp_path().keep().expect("keep")
}

fn run_lines(src: &str) -> Vec<String> {
    let path = write_temp(src);
    let mut opts = syx_driver::DriverOptions::default();
    // Exercise product default JIT; companion test forces interpreter.
    let (code, printed) = syx_driver::run_file_printed(&path, &opts)
        .unwrap_or_else(|e| panic!("run failed: {e}"));
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    let _ = std::fs::remove_file(&path);
    let _ = &mut opts;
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
    print(String(format: "n=%d", 42))
    print(String(format: "%@-%@", "a", "b"))
    print(String(format: "%d%%", 7))
    print(String(format: "plain"))
    print(String(format: "%i", -3))
}
"#;

#[test]
fn string_format_narrow_default_path() {
    assert_eq!(
        run_lines(SRC),
        ["n=42", "a-b", "7%", "plain", "-3"]
    );
}

#[test]
fn string_format_narrow_interpreter() {
    assert_eq!(
        run_lines_no_jit(SRC),
        ["n=42", "a-b", "7%", "plain", "-3"]
    );
}

#[test]
fn string_format_missing_arg_is_r003() {
    let path = write_temp(
        r#"
func main() {
    print(String(format: "%d"))
}
"#,
    );
    let err = syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default())
        .expect_err("expected R003");
    let msg = format!("{err}");
    assert!(
        msg.contains("R003") || msg.contains("missing argument"),
        "got={msg}"
    );
    let _ = std::fs::remove_file(&path);
}
