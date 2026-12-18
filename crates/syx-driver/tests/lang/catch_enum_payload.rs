//! Patterned catch binds an enum payload: `catch E.bad(let n)`.

use std::io::Write;

fn write_temp(src: &str) -> std::path::PathBuf {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    f.into_temp_path().keep().expect("keep")
}

#[test]
fn catch_enum_payload_prints_associated_int() {
    let path = write_temp(
        r#"
enum E: Error { case bad(Int) }
func boom() throws { throw E.bad(9) }
func main() {
    do { try boom() } catch E.bad(let n) { print(n) }
}
"#,
    );
    let (code, printed) =
        syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default())
            .expect("catch E.bad(let n) must run");
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    assert_eq!(printed.iter().map(|s| s.trim()).collect::<Vec<_>>(), ["9"]);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn catch_enum_case_without_payload_still_runs() {
    let path = write_temp(
        r#"
enum E: Error { case bad }
func boom() throws { throw E.bad }
func main() {
    do { try boom() } catch E.bad { print("c") }
}
"#,
    );
    let (code, printed) =
        syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default())
            .expect("catch E.bad must still run");
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    assert_eq!(printed.iter().map(|s| s.trim()).collect::<Vec<_>>(), ["c"]);
    let _ = std::fs::remove_file(&path);
}
