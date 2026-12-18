//! Remaining ICE / mis-report fixes: static let, Optional/nil compare,
//! multi-stmt closures, collection field defaults.

use syx_config::PermissionGrants;
use syx_driver::{compile_and_run_embedded, DriverOptions};

fn run(src: &str) -> (i32, Vec<String>) {
    let out = compile_and_run_embedded(src, &DriverOptions::default())
        .unwrap_or_else(|e| panic!("expected success, got {e:?}"));
    (out.exit_code, out.printed)
}

fn run_allow_env(src: &str) -> (i32, Vec<String>) {
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    cfg.permission = PermissionGrants {
        sandbox: true,
        allow_net: false,
        allow_fs: false,
        allow_env: true,
        allow_process: false,
        allow_plugin: false,
    };
    syx_config::install_runtime_config(cfg);
    let result = compile_and_run_embedded(src, &DriverOptions::default());
    syx_config::install_runtime_config(prev);
    let out = result.unwrap_or_else(|e| panic!("expected success with allow-env, got {e:?}"));
    (out.exit_code, out.printed)
}

#[test]
fn static_let_reads_type_level_value() {
    let src = r#"
class M { static let k: Int = 5 }
func main() { print(M.k); return 0 }
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0);
    assert_eq!(printed.iter().map(|s| s.trim()).collect::<Vec<_>>(), ["5"]);
}

#[test]
fn static_let_cross_method_read() {
    let src = r#"
class A { static let k: Int = 5 }
class B { static func f() -> Int { return A.k } }
func main() { print(B.f()); return 0 }
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0);
    assert_eq!(printed.iter().map(|s| s.trim()).collect::<Vec<_>>(), ["5"]);
}

#[test]
fn static_let_reassign_rejected() {
    let src = r#"
class M { static let k: Int = 5 }
func main() { M.k = 6; return 0 }
"#;
    match compile_and_run_embedded(src, &DriverOptions::default()) {
        Err(e) if e.code.as_deref() == Some("S057") => {}
        Err(e) => panic!("expected S057, got {e:?}"),
        Ok(r) => panic!("expected S057, ran {:?}", r.printed),
    }
}

#[test]
fn optional_nil_compare_int() {
    let src = r#"
func main() {
  let x: Int? = nil
  print(x == nil)
  let y: Int? = 1
  print(y != nil)
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        ["true", "true"]
    );
}

#[test]
fn optional_nil_compare_fn_result() {
    let src = r#"
func f() -> String? { return nil }
func main() {
  print(f() != nil)
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        ["false"]
    );
}

#[test]
fn env_get_ne_nil_with_allow_env() {
    // Host call returns String; `!= nil` must not S016 on Optional(InferenceVar).
    let src = r#"
func main() {
  print(__syx_env_get("HOME") != nil)
  return 0
}
"#;
    let (code, printed) = run_allow_env(src);
    assert_eq!(code, 0, "printed={printed:?}");
    assert!(
        printed
            .iter()
            .any(|s| s.trim() == "true" || s.trim() == "false"),
        "expected bool print, got {printed:?}"
    );
}

#[test]
fn closure_trailing_expr_returns_value() {
    let src = r#"
func makeCounter() -> () -> Int {
  var n = 0
  return { n = n + 1; n }
}
func main() {
  let c = makeCounter()
  print(c())
  print(c())
  print(c())
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        ["1", "2", "3"]
    );
}

#[test]
fn closure_explicit_return_under_hof_result() {
    let src = r#"
func makeCounter() -> () -> Int {
  var n = 0
  return { n += 1; return n }
}
func main() {
  let c = makeCounter()
  print(c())
  print(c())
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        ["1", "2"]
    );
}

#[test]
fn closure_side_effect_block_still_works() {
    let src = r#"
func main() {
  var n = 0
  let f = { n += 1; print(n) }
  f()
  f()
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        ["1", "2"]
    );
}

#[test]
fn struct_array_field_default_not_nil() {
    let src = r#"
struct Box {
  var xs: Array<Int> = [1, 2]
}
func main() {
  let b = Box()
  print(b.xs)
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    let joined = printed.join("\n");
    assert!(
        !joined.contains("nil"),
        "Array default must not be nil: {printed:?}"
    );
    assert!(
        joined.contains('1') && joined.contains('2'),
        "expected array elements: {printed:?}"
    );
}

#[test]
fn struct_dict_field_default_not_nil() {
    let src = r#"
struct Box {
  var d: Dictionary<String, Int> = ["a": 1]
}
func main() {
  let b = Box()
  print(b.d)
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    let joined = printed.join("\n");
    assert!(
        !joined.contains("nil"),
        "Dict default must not be nil: {printed:?}"
    );
}

#[test]
fn class_array_field_default_empty_init() {
    let src = r#"
class C {
  var xs: Array<Int> = [9]
  init() {}
}
func main() {
  let c = C()
  print(c.xs)
  return 0
}
"#;
    let (code, printed) = run(src);
    assert_eq!(code, 0, "printed={printed:?}");
    let joined = printed.join("\n");
    assert!(!joined.contains("nil"), "class Array default: {printed:?}");
    assert!(joined.contains('9'), "expected 9: {printed:?}");
}
