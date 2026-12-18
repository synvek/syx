//! `@Around` advice is a `print(...)` expression statement.
//! Print consumes its operand; the following Pop must not underflow (MIR024).

use std::io::Write;

fn run_src(src: &str) -> (i32, Vec<String>) {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    let path = f.into_temp_path().keep().expect("keep");
    let out = syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default());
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
fn around_advice_print_does_not_underflow() {
    let (code, printed) = run_src(
        r#"
import DI

@Service
class App {
    init() {}
    @Around
    func run() -> String {
        print("__body__:run")
        return "ok"
    }
}

func main() {
    let app = Di.resolve("App")
    print(app.run())
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    let lines: Vec<&str> = printed.iter().map(|s| s.trim()).collect();
    assert_eq!(
        lines,
        vec!["__around__:run", "__body__:run", "ok"],
        "printed={printed:?}"
    );
}
