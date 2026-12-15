//! `defer` / `inout` emit dedicated S070 / S071 (≠ bare S002 / P001).

use syx_diagnostics::SourceFile;
use syx_parser::Parser;

fn parse_err_code(src: &str) -> Option<String> {
    let file = SourceFile::new("test.sy", src);
    match Parser::parse(file) {
        Err(d) => d.code.clone(),
        Ok(_) => None,
    }
}

fn parse_err_message(src: &str) -> String {
    let file = SourceFile::new("test.sy", src);
    match Parser::parse(file) {
        Err(d) => d.message,
        Ok(_) => String::new(),
    }
}

#[test]
fn defer_block_is_s070_not_s002() {
    let src = r#"
func main() {
  defer { print("d") }
  print("a")
}
"#;
    assert_eq!(parse_err_code(src).as_deref(), Some("S070"));
    let msg = parse_err_message(src);
    assert!(msg.contains("does not support 'defer'"), "{msg}");
    assert!(!msg.contains("Undefined identifier"), "{msg}");
}

#[test]
fn defer_with_cleanup_hint() {
    let src = "func f() { defer { } }\n";
    assert_eq!(parse_err_code(src).as_deref(), Some("S070"));
    let msg = parse_err_message(src);
    assert!(msg.contains("clean up explicitly"), "{msg}");
}

#[test]
fn inout_type_is_s071_not_p001() {
    let src = r#"
func bump(_ x: inout Int) { x += 1 }
func main() {
  var n = 1
  bump(&n)
  print(n)
}
"#;
    assert_eq!(parse_err_code(src).as_deref(), Some("S071"));
    let msg = parse_err_message(src);
    assert!(msg.contains("does not support 'inout'"), "{msg}");
    assert!(msg.contains("&mut T"), "{msg}");
}

#[test]
fn inout_prefix_param_is_s071() {
    let src = "func bump(inout x: Int) {}\nfunc main() {}\n";
    assert_eq!(parse_err_code(src).as_deref(), Some("S071"));
}
