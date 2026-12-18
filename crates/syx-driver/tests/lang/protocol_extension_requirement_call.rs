//! Protocol extension default that calls a protocol requirement.
//! `name()` inside `greet` is `self.name()`, not a free function.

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
fn protocol_extension_greet_calls_requirement() {
    let (code, printed) = run_src(
        r#"
protocol Named { func name() -> String }
extension Named {
    func greet() -> String { return "hi " + name() }
}
struct Person: Named {
    func name() -> String { return "Ada" }
}
func main() { print(Person().greet()) }
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert_eq!(lines, vec!["hi Ada"], "printed={printed:?}");
}
