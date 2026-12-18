//! `make().dist()` must call `Point.dist`, not ObjectGet the name (nil).
//! The receiver is a call, so dispatch needs the semantic method binding
//! (or the span→type table filled from that same resolution).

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
fn call_result_method_prints_field() {
    let (code, printed) = run_src(
        r#"
struct Point {
    var x: Int
    func dist() -> Int { return self.x }
}
func make() -> Point { return Point(x: 4) }
func main() {
    print(make().dist())
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert_eq!(lines, vec!["4"], "printed={printed:?}");
}
