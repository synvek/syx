//! `sorted(by:)` orders non-Comparable elements; bare `sorted()` still requires Comparable.

use std::io::Write;

use syx_diagnostics::SourceFile;
use syx_parser::Parser;
use syx_semantic::SemanticAnalyzer;

fn run(src: &str) -> (i32, Vec<String>) {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    let path = f.into_temp_path().keep().expect("keep");
    let (code, printed) =
        syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default()).expect("run");
    let _ = std::fs::remove_file(&path);
    (code, printed)
}

fn error_codes(src: &str) -> Vec<String> {
    let file = SourceFile::new("test.sy", src);
    let module = Parser::parse(file).expect("parse");
    match SemanticAnalyzer::analyze(&module) {
        Err(d) => d.code.into_iter().collect(),
        Ok(a) => a.errors.iter().filter_map(|e| e.code.clone()).collect(),
    }
}

#[test]
fn sorted_by_struct_field_prints_min() {
    let (code, printed) = run(r#"
struct Item { var n: Int }
func main() {
    let xs = [Item(n: 3), Item(n: 1)].sorted(by: { $0.n < $1.n })
    print(xs[0].n)
}
"#);
    assert_eq!(code, 0, "{printed:?}");
    assert!(
        printed.iter().any(|l| l.trim() == "1"),
        "expected 1, got {printed:?}"
    );
}

#[test]
fn sorted_by_labeled_comparator_skips_comparable() {
    let codes = error_codes(
        r#"
struct Item { var n: Int }
func main() {
    let xs = [Item(n: 3), Item(n: 1)].sorted(by: { $0.n < $1.n })
    print(xs[0].n)
}
"#,
    );
    assert!(
        !codes.iter().any(|c| c == "S057"),
        "comparator must not require Comparable, got {codes:?}"
    );
}

#[test]
fn sorted_without_comparator_still_requires_comparable() {
    let codes = error_codes(
        r#"
struct Item { var n: Int }
func main() {
    let xs = [Item(n: 3), Item(n: 1)].sorted()
    print(xs[0].n)
}
"#,
    );
    assert!(
        codes.iter().any(|c| c == "S057"),
        "bare sorted() must require Comparable, got {codes:?}"
    );
}
