//! Class stored property whose type is inferred from the initializer.
//! `var n = 0` must be Int so `n += 1` type-checks and `Counter()` starts at 0.

use std::io::Write;

use syx_driver::DriverOptions;

fn run_src(src: &str) -> (i32, Vec<String>) {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    let path = f.into_temp_path().keep().expect("keep");
    let out = syx_driver::run_file_printed(&path, &DriverOptions::default());
    let _ = std::fs::remove_file(&path);
    out.unwrap_or_else(|e| {
        panic!(
            "expected Ok, got {}:{}",
            e.code.as_deref().unwrap_or("?"),
            e.message
        )
    })
}

#[test]
fn class_inferred_counter_increments() {
    let (code, printed) = run_src(
        r#"
class Counter {
    var n = 0
    func inc() { n += 1 }
}
func main() {
    let c = Counter()
    for _ in 0..<5 { c.inc() }
    print(c.n)
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert_eq!(lines, vec!["5"], "printed={printed:?}");
}
