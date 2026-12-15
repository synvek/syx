//! `syx check` reports every independent diagnostic from one source.
//! Parse errors come from `Parser::parse_collecting`. Semantic errors come from
//! the authoritative compile pass (desugar + imports), not a second thin walk.

use std::io::Write;

use syx_driver::{check_file_with_options, DriverOptions};

fn check_src(src: &str) -> Vec<syx_diagnostics::SyxDiagnostic> {
    let mut file = tempfile::Builder::new()
        .suffix(".sy")
        .tempfile()
        .expect("temp file");
    file.write_all(src.as_bytes()).expect("write");
    let path = file.into_temp_path();
    check_file_with_options(&path, &DriverOptions::default()).expect_err("source must fail check")
}

fn count_code(diags: &[syx_diagnostics::SyxDiagnostic], code: &str) -> usize {
    diags
        .iter()
        .filter(|diag| diag.code.as_deref() == Some(code))
        .count()
}

#[test]
fn check_reports_multiple_syntax_errors() {
    let diags = check_src(
        r#"
func broken_a()
func broken_b()
func main() {}
"#,
    );
    let p001 = count_code(&diags, "P001");
    assert!(
        diags.len() >= 2 && p001 >= 2,
        "expected ≥2 syntax diagnostics, got {p001} P001 in {diags:?}"
    );
}

#[test]
fn check_reports_multiple_undefined_names() {
    let diags = check_src(
        r#"
func main() {
    print(undefined_aaa)
    print(undefined_bbb)
}
"#,
    );
    let s002 = count_code(&diags, "S002");
    assert!(
        diags.len() >= 2 && s002 >= 2,
        "expected ≥2 undefined-name diagnostics, got {s002} S002 in {diags:?}"
    );
}

#[test]
fn check_reports_multiple_type_mismatches() {
    // Top-level statements are desugared into a wrapper before semantic analysis.
    // Both mismatches must survive that pass and be reported together.
    let diags = check_src(
        r#"
let a: Int = "no"
let b: Int = "nope"
"#,
    );
    let s004 = count_code(&diags, "S004");
    assert!(
        diags.len() >= 2 && s004 >= 2,
        "expected ≥2 type-mismatch diagnostics, got {s004} S004 in {diags:?}"
    );
}
