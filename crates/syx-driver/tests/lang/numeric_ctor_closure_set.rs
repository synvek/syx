//! Numeric constructors, stored-closure calls, Hashable set dedup.
//! These go through `syx run`'s linked prelude (`run_file_printed`), not the
//! prelude-free embed compiler.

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
fn double_and_int_constructors() {
    let (code, printed) = run_src(
        r#"
func main() {
    let d = Double(3)
    print(d)
    let n = Int(3.5)
    print(n)
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    // Whole-valued floats use the same display as `print(3.0)` / `Math.ln(e)` (`3`, not `3.0`).
    assert_eq!(lines, vec!["3", "3"], "printed={printed:?}");
}

#[test]
fn closure_property_and_subscript() {
    let (code, printed) = run_src(
        r#"
struct Btn { var onTap: () -> String }
func adder(_ n: Int) -> (Int) -> Int { return { x in x + n } }
func main() {
    let b = Btn(onTap: { "tapped" })
    print(b.onTap())
    let fs = [adder(1), adder(2)]
    print(fs[1](10))
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert_eq!(lines, vec!["tapped", "12"], "printed={printed:?}");
}

#[test]
fn hashable_struct_set_dedup() {
    let (code, printed) = run_src(
        r#"
struct P: Hashable {
    var x: Int
    var y: Int
}
func main() {
    var s: Set<P> = []
    s.insert(P(x: 1, y: 2))
    s.insert(P(x: 1, y: 2))
    print(s.count)
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert_eq!(lines, vec!["1"], "printed={printed:?}");
}
