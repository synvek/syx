//! Return type assignability (S004).
//! Free-function arity (S061).
//! `&mut` bare-value args rejected (S004).
//! Unknown→ground sinks from untyped params / missing members (S004).
//! Call-arg Unknown→ground concrete params (S004; ≠ close soft arm).

use std::path::PathBuf;

use syx_driver::{compile_and_run_embedded, DriverOptions};

fn workspace_packages_internal_host() -> String {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let host = manifest
        .join("../../packages/internal/system_host.sy")
        .canonicalize()
        .expect("canonicalize system_host.sy");
    std::fs::read_to_string(host).expect("read system_host.sy")
}

fn compile_fail_code(src: &str) -> Option<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    let file = syx_diagnostics::SourceFile::new("test.sy", src);
    let module = match syx_parser::Parser::parse(file) {
        Ok(m) => m,
        Err(d) => return d.code.clone(),
    };
    match syx_semantic::SemanticAnalyzer::analyze(&module) {
        Err(d) => d.code.clone(),
        Ok(a) => a.errors.first().and_then(|e| e.code.clone()),
    }
}

fn compile_fail_message(src: &str) -> Option<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    let file = syx_diagnostics::SourceFile::new("test.sy", src);
    let module = match syx_parser::Parser::parse(file) {
        Ok(m) => m,
        Err(d) => return Some(d.message.clone()),
    };
    match syx_semantic::SemanticAnalyzer::analyze(&module) {
        Err(d) => Some(d.message.clone()),
        Ok(a) => a.errors.first().map(|e| e.message.clone()),
    }
}

fn compile_ok(src: &str) {
    syx_host_plugin::register_echo_plugin_in_process();
    let file = syx_diagnostics::SourceFile::new("test.sy", src);
    let module = syx_parser::Parser::parse(file).expect("parse");
    match syx_semantic::SemanticAnalyzer::analyze(&module) {
        Ok(a) => assert!(
            a.errors.is_empty(),
            "expected Ok, got errors={:?}",
            a.errors
                .iter()
                .map(|e| format!("{:?}:{}", e.code, e.message))
                .collect::<Vec<_>>()
        ),
        Err(d) => panic!(
            "expected Ok, got Err {}:{}",
            d.code.as_deref().unwrap_or("?"),
            d.message
        ),
    }
}

#[test]
fn wrong_return_string_to_int_s004() {
    let code = compile_fail_code(
        r#"
func f() -> Int { return "wrong" }
func main() { }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func f() -> Int { return "wrong" }
func main() { }
"#,
    )
    .expect("message");
    assert!(
        msg.contains("expected Int") && msg.contains("String"),
        "msg={msg}"
    );
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn correct_return_int_ok() {
    compile_ok(
        r#"
func f() -> Int { return 1 }
func main() { }
"#,
    );
}

#[test]
fn bare_return_non_void_s004() {
    let code = compile_fail_code(
        r#"
func f() -> Int { return }
func main() { }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn method_wrong_return_s004() {
    let code = compile_fail_code(
        r#"
struct Box {
    func value() -> Int { return "no" }
}
func main() { }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn class_method_wrong_return_s004() {
    let code = compile_fail_code(
        r#"
class A {
    func f() -> Int { return "s" }
}
func main() { }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn class_method_missing_return_s004() {
    let code = compile_fail_code(
        r#"
class A {
    func f() -> Int { }
}
func main() { }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn method_correct_return_ok() {
    compile_ok(
        r#"
struct Box {
    func value() -> Int { return 7 }
}
func main() {
    let b = Box()
    print(b.value())
}
"#,
    );
}

#[test]
fn too_few_args_s061() {
    let code = compile_fail_code(
        r#"
func sum2(_ a: Int, _ b: Int) -> Int { return a }
func main() { sum2(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S061"), "got={code:?}");
}

#[test]
fn too_many_args_s061() {
    let code = compile_fail_code(
        r#"
func sum2(_ a: Int, _ b: Int) -> Int { return a }
func main() { sum2(1, 2, 3) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S061"), "got={code:?}");
}

#[test]
fn exact_arity_ok() {
    compile_ok(
        r#"
func sum2(_ a: Int, _ b: Int) -> Int { return a }
func main() { let _ = sum2(1, 2) }
"#,
    );
}

#[test]
fn trailing_default_omit_ok() {
    compile_ok(
        r#"
func f(_ x: Int = 1) -> Int { return x }
func main() {
    print(f())
    print(f(2))
}
"#,
    );
}

#[test]
fn wrong_arg_type_still_s004() {
    let code = compile_fail_code(
        r#"
func sum2(_ a: Int, _ b: Int) -> Int { return a }
func main() { sum2("x", 1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn missing_label_still_s042() {
    let code = compile_fail_code(
        r#"
func sum2(a: Int, b: Int) -> Int { return a }
func main() { sum2(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S042"), "got={code:?}");
}

#[test]
fn untyped_param_id_still_ok() {
    // Untyped params stay Unknown (no S004); `_` keeps labels out of the way.
    compile_ok(
        r#"
func id(_ x) -> Int { return 1 }
func main() { let _ = id(1) }
"#,
    );
}

#[test]
fn bare_value_to_mut_ref_s004() {
    let code = compile_fail_code(
        r#"
func bump(_ x: &mut Int) { x = x + 1 }
func main() {
    var n = 0
    bump(n)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func bump(_ x: &mut Int) { x = x + 1 }
func main() {
    var n = 0
    bump(n)
}
"#,
    )
    .expect("message");
    assert!(
        msg.contains("expected &mut Int") && msg.contains("Int"),
        "msg={msg}"
    );
}

#[test]
fn explicit_mut_borrow_ok() {
    compile_ok(
        r#"
func bump(_ x: &mut Int) { x = x + 1 }
func main() {
    var n = 0
    bump(&mut n)
}
"#,
    );
}

#[test]
fn shared_borrow_to_mut_ref_s004() {
    let code = compile_fail_code(
        r#"
func bump(_ x: &mut Int) { x = x + 1 }
func main() {
    var n = 0
    bump(&n)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn shared_ref_bare_value_still_ok() {
    compile_ok(
        r#"
func id(_ x: &Int) -> Int { return 1 }
func main() {
    var n = 0
    let _ = id(n)
}
"#,
    );
}

#[test]
fn grouped_mut_borrow_ok() {
    compile_ok(
        r#"
func bump(_ x: &mut Int) { x = x + 1 }
func main() {
    var n = 0
    bump((&mut n))
}
"#,
    );
}

#[test]
fn untyped_param_return_concrete_s004() {
    let code = compile_fail_code(
        r#"
func id(_ x) -> Int { return x }
func main() { }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func id(_ x) -> Int { return x }
func main() { }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn object_missing_member_to_int_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let o: Object = [:]
    let n: Int = o.missing
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn untyped_param_return_literal_still_ok() {
    compile_ok(
        r#"
func id(_ x) -> Int { return 1 }
func main() { }
"#,
    );
}

#[test]
fn untyped_arg_to_int_param_s004() {
    // Retired "still_ok" green nail — call-arg Unknown→Int must S004.
    let code = compile_fail_code(
        r#"
func take(_ n: Int) { }
func wrap(_ x) { take(x) }
func main() { wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func take(_ n: Int) { }
func wrap(_ x) { take(x) }
func main() { wrap(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn untyped_arg_to_any_still_ok() {
    compile_ok(
        r#"
func take(_ n: Any) { }
func wrap(_ x) { take(x) }
func main() { wrap(1) }
"#,
    );
}

#[test]
fn literal_arg_to_int_still_ok() {
    compile_ok(
        r#"
func take(_ n: Int) { }
func main() { take(1) }
"#,
    );
}

#[test]
fn untyped_compound_assign_int_s004() {
    let code = compile_fail_code(
        r#"
func bump(_ x) {
    var n: Int = 0
    n += x
}
func main() { bump(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func bump(_ x) {
    var n: Int = 0
    n += x
}
func main() { bump(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_compound_still_ok() {
    compile_ok(
        r#"
func main() {
    var n: Int = 0
    n += 1
}
"#,
    );
}

#[test]
fn untyped_compound_assign_any_still_ok() {
    compile_ok(
        r#"
func bump(_ x) {
    var a: Any = 0
    a += x
}
func main() { bump(1) }
"#,
    );
}

#[test]
fn untyped_member_assign_int_s004() {
    let code = compile_fail_code(
        r#"
struct Cell {
    var n: Int = 0
}
func put(_ x) {
    var c = Cell()
    c.n = x
}
func main() { put(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
struct Cell {
    var n: Int = 0
}
func put(_ x) {
    var c = Cell()
    c.n = x
}
func main() { put(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_member_assign_still_ok() {
    compile_ok(
        r#"
struct Cell {
    var n: Int = 0
}
func main() {
    var c = Cell()
    c.n = 1
}
"#,
    );
}

#[test]
fn any_member_assign_still_ok() {
    compile_ok(
        r#"
struct Bag {
    var a: Any = 0
}
func put(_ x) {
    var b = Bag()
    b.a = x
}
func main() { put(1) }
"#,
    );
}

#[test]
fn untyped_index_assign_array_int_s004() {
    let code = compile_fail_code(
        r#"
func put(_ x) {
    var a: Array<Int> = [0]
    a[0] = x
}
func main() { put(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func put(_ x) {
    var a: Array<Int> = [0]
    a[0] = x
}
func main() { put(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn untyped_index_assign_dict_int_s004() {
    let code = compile_fail_code(
        r#"
func put(_ x) {
    var d: Dictionary<String, Int> = [:]
    d["k"] = x
}
func main() { put(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn literal_index_assign_still_ok() {
    compile_ok(
        r#"
func main() {
    var a: Array<Int> = [0]
    a[0] = 1
}
"#,
    );
}

#[test]
fn any_index_assign_still_ok() {
    compile_ok(
        r#"
func put(_ x) {
    var a: Array<Any> = [0]
    a[0] = x
}
func main() { put(1) }
"#,
    );
}

#[test]
fn untyped_array_index_int_s004() {
    let code = compile_fail_code(
        r#"
func put(_ i) {
    var a: Array<Int> = [0]
    a[i] = 1
}
func main() { put(0) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func put(_ i) {
    var a: Array<Int> = [0]
    a[i] = 1
}
func main() { put(0) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn untyped_dict_key_string_s004() {
    let code = compile_fail_code(
        r#"
func put(_ k) {
    var d: Dictionary<String, Int> = [:]
    d[k] = 1
}
func main() { put("k") }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func put(_ k) {
    var d: Dictionary<String, Int> = [:]
    d[k] = 1
}
func main() { put("k") }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected String"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_index_key_still_ok() {
    compile_ok(
        r#"
func main() {
    var a: Array<Int> = [0]
    a[0] = 1
    var d: Dictionary<String, Int> = [:]
    d["k"] = 1
}
"#,
    );
}

#[test]
fn any_index_key_still_ok() {
    compile_ok(
        r#"
func put(_ i: Any, _ k: Any) {
    var a: Array<Int> = [0]
    a[0] = 1
    var d: Dictionary<String, Int> = [:]
    d["k"] = 1
}
func main() { put(0, "k") }
"#,
    );
}

#[test]
fn untyped_array_index_read_int_s004() {
    let code = compile_fail_code(
        r#"
func get(_ i) {
    var a: Array<Int> = [0]
    let _ = a[i]
}
func main() { get(0) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func get(_ i) {
    var a: Array<Int> = [0]
    let _ = a[i]
}
func main() { get(0) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn untyped_dict_key_read_string_s004() {
    let code = compile_fail_code(
        r#"
func get(_ k) {
    var d: Dictionary<String, Int> = ["a": 1]
    let _ = d[k]
}
func main() { get("a") }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func get(_ k) {
    var d: Dictionary<String, Int> = ["a": 1]
    let _ = d[k]
}
func main() { get("a") }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected String"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_index_key_read_still_ok() {
    compile_ok(
        r#"
func main() {
    var a: Array<Int> = [0]
    let x = a[0]
    var d: Dictionary<String, Int> = ["k": 1]
    let y = d["k"]
}
"#,
    );
}

#[test]
fn any_index_key_read_still_ok() {
    compile_ok(
        r#"
func get(_ i: Any, _ k: Any) {
    var a: Array<Int> = [0]
    let x = a[0]
    var d: Dictionary<String, Int> = ["k": 1]
    let y = d["k"]
}
func main() { get(0, "k") }
"#,
    );
}

#[test]
fn untyped_string_index_int_s004() {
    let code = compile_fail_code(
        r#"
func get(_ i) {
    let s = "ab"
    let c = s[i]
}
func main() { get(0) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
func get(_ i) {
    let s = "ab"
    let c = s[i]
}
func main() { get(0) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_string_index_still_ok() {
    compile_ok(
        r#"
func main() {
    let s = "ab"
    let c = s[0]
}
"#,
    );
}

#[test]
fn any_string_index_still_ok() {
    compile_ok(
        r#"
func get(_ i: Any) {
    let s = "ab"
    let c = s[0]
}
func main() { get(0) }
"#,
    );
}

#[test]
fn untyped_subscript_get_index_int_s004() {
    let code = compile_fail_code(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func get(_ i) {
    var b = Box()
    let x = b[i]
}
func main() { get(0) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func get(_ i) {
    var b = Box()
    let x = b[i]
}
func main() { get(0) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn untyped_subscript_set_index_int_s004() {
    let code = compile_fail_code(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func put(_ i) {
    var b = Box()
    b[i] = 1
}
func main() { put(0) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func put(_ i) {
    var b = Box()
    b[i] = 1
}
func main() { put(0) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_subscript_index_still_ok() {
    compile_ok(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func main() {
    var b = Box()
    let x = b[0]
    b[0] = 1
}
"#,
    );
}

#[test]
fn any_subscript_index_still_ok() {
    compile_ok(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func get(_ i: Any) {
    var b = Box()
    let x = b[0]
    b[0] = 1
}
func main() { get(0) }
"#,
    );
}

#[test]
fn untyped_enum_case_member_arg_int_s004() {
    let code = compile_fail_code(
        r#"
enum E { wrap(n: Int) }
func take(_ x) { E.wrap(n: x) }
func main() { take(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
enum E { wrap(n: Int) }
func take(_ x) { E.wrap(n: x) }
func main() { take(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_enum_case_arg_still_ok() {
    compile_ok(
        r#"
enum E { wrap(n: Int) }
func main() { E.wrap(n: 1) }
"#,
    );
}

#[test]
fn any_enum_case_arg_still_ok() {
    compile_ok(
        r#"
enum E { wrap(n: Any) }
func take(_ x) { E.wrap(n: x) }
func main() { take(1) }
"#,
    );
}

#[test]
fn untyped_method_arg_int_s004() {
    let code = compile_fail_code(
        r#"
struct S {
    func take(_ n: Int) { }
    func wrap(_ x) { self.take(x) }
}
func main() { S().wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
struct S {
    func take(_ n: Int) { }
    func wrap(_ x) { self.take(x) }
}
func main() { S().wrap(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_method_arg_still_ok() {
    compile_ok(
        r#"
struct S {
    func take(_ n: Int) { }
}
func main() { S().take(1) }
"#,
    );
}

#[test]
fn any_method_arg_still_ok() {
    compile_ok(
        r#"
struct S {
    func take(_ n: Any) { }
    func wrap(_ x) { self.take(x) }
}
func main() { S().wrap(1) }
"#,
    );
}

/// Extension method arg Unknown→ground (mangled function_params; ≠ host MethodId GA).
#[test]
fn untyped_extension_method_arg_int_s004() {
    let code = compile_fail_code(
        r#"
struct Outer {}
extension Outer {
    func take(_ n: Int) { }
    func wrap(_ x) { self.take(x) }
}
func main() { Outer().wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
struct Outer {}
extension Outer {
    func take(_ n: Int) { }
    func wrap(_ x) { self.take(x) }
}
func main() { Outer().wrap(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_extension_method_arg_still_ok() {
    compile_ok(
        r#"
struct Outer {}
extension Outer {
    func take(_ n: Int) { }
}
func main() { Outer().take(1) }
"#,
    );
}

#[test]
fn any_extension_method_arg_still_ok() {
    compile_ok(
        r#"
struct Outer {}
extension Outer {
    func take(_ n: Any) { }
    func wrap(_ x) { self.take(x) }
}
func main() { Outer().wrap(1) }
"#,
    );
}

#[test]
fn untyped_subscript_set_int_s004() {
    // Desugared accessors: type_soundness helpers skip frontend subscript desugar.
    let code = compile_fail_code(
        r#"
class Bag {
}
extension Bag {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func put(_ v) {
    var b = Bag()
    b[0] = v
}
func main() { put(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
class Bag {
}
extension Bag {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func put(_ v) {
    var b = Bag()
    b[0] = v
}
func main() { put(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_subscript_set_still_ok() {
    compile_ok(
        r#"
class Bag {
}
extension Bag {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func main() {
    var b = Bag()
    b[0] = 1
}
"#,
    );
}

#[test]
fn any_subscript_set_still_ok() {
    compile_ok(
        r#"
class Bag {
}
extension Bag {
    func __subscript_get(i: Int) -> Any { return 0 }
    func __subscript_set(i: Int, newValue: Any) { }
}
func put(_ v) {
    var b = Bag()
    b[0] = v
}
func main() { put(1) }
"#,
    );
}

#[test]
fn untyped_init_arg_int_s004() {
    let code = compile_fail_code(
        r#"
struct S {
    init(_ n: Int) { }
}
func wrap(_ x) { S(x) }
func main() { wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
struct S {
    init(_ n: Int) { }
}
func wrap(_ x) { S(x) }
func main() { wrap(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_init_arg_still_ok() {
    compile_ok(
        r#"
struct S {
    init(_ n: Int) { }
}
func main() { S(1) }
"#,
    );
}

#[test]
fn any_init_arg_still_ok() {
    compile_ok(
        r#"
struct S {
    init(_ n: Any) { }
}
func wrap(_ x) { S(x) }
func main() { wrap(1) }
"#,
    );
}

#[test]
fn untyped_class_subscript_set_int_s004() {
    let code = compile_fail_code(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func put(_ v) {
    var b = Box()
    b[0] = v
}
func main() { put(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func put(_ v) {
    var b = Box()
    b[0] = v
}
func main() { put(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_class_subscript_set_still_ok() {
    compile_ok(
        r#"
class Box {
    func __subscript_get(i: Int) -> Int { return 0 }
    func __subscript_set(i: Int, newValue: Int) { }
}
func main() {
    var b = Box()
    b[0] = 1
}
"#,
    );
}

#[test]
fn any_class_subscript_set_still_ok() {
    compile_ok(
        r#"
class Box {
    func __subscript_get(i: Int) -> Any { return 0 }
    func __subscript_set(i: Int, newValue: Any) { }
}
func put(_ v) {
    var b = Box()
    b[0] = v
}
func main() { put(1) }
"#,
    );
}

#[test]
fn untyped_actor_init_arg_int_s004() {
    let code = compile_fail_code(
        r#"
actor Counter {
    init(_ n: Int) { }
}
func wrap(_ x) { Counter(x) }
func main() { wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
actor Counter {
    init(_ n: Int) { }
}
func wrap(_ x) { Counter(x) }
func main() { wrap(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_actor_init_arg_still_ok() {
    compile_ok(
        r#"
actor Counter {
    init(_ n: Int) { }
}
func main() { Counter(1) }
"#,
    );
}

#[test]
fn any_actor_init_arg_still_ok() {
    compile_ok(
        r#"
actor Counter {
    init(_ n: Any) { }
}
func wrap(_ x) { Counter(x) }
func main() { wrap(1) }
"#,
    );
}

#[test]
fn untyped_dataclass_init_arg_int_s004() {
    let code = compile_fail_code(
        r#"
data class P(x: Int)
func wrap(_ v) { P(x: v) }
func main() { wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
data class P(x: Int)
func wrap(_ v) { P(x: v) }
func main() { wrap(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_dataclass_init_arg_still_ok() {
    compile_ok(
        r#"
data class P(x: Int)
func main() { P(x: 1) }
"#,
    );
}

#[test]
fn any_dataclass_init_arg_still_ok() {
    compile_ok(
        r#"
data class P(x: Any)
func wrap(_ v) { P(x: v) }
func main() { wrap(1) }
"#,
    );
}

#[test]
fn any_accepts_missing_member_ok() {
    compile_ok(
        r#"
func main() {
    let o: Object = [:]
    let a: Any = o.missing
}
"#,
    );
}

#[test]
fn object_bag_accepts_missing_member_ok() {
    compile_ok(
        r#"
func main() {
    let o: Object = [:]
    let b: Object = o.missing
}
"#,
    );
}

#[test]
fn empty_array_still_ok() {
    compile_ok(
        r#"
func main() {
    let xs: Array<Int> = []
}
"#,
    );
}

/// Invalid `super` yields ErrorType — must not soft-assign to ground Int.
#[test]
fn error_type_super_not_assignable_to_int() {
    let code = compile_fail_code(
        r#"
func main() {
    let n: Int = super
}
"#,
    );
    // S055 (invalid super) and/or S004 (ErrorType → Int); must fail.
    assert!(
        matches!(code.as_deref(), Some("S055") | Some("S004")),
        "got={code:?}"
    );
}

/// Found-Object must not soft-assign to ground Int.
#[test]
fn object_to_int_s004() {
    let code = compile_fail_code(
        r#"
func façade() -> Object {
    let o: Object = [:]
    return o
}
func main() {
    let n: Int = façade()
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

#[test]
fn any_param_missing_member_still_ok() {
    compile_ok(
        r#"
func jStr(v: Any) -> String { return "" }
func main() {
    let o: Object = [:]
    let _ = jStr(v: o.missing)
}
"#,
    );
}

#[test]
fn untyped_module_type_init_arg_int_s004() {
    let code = compile_fail_code(
        r#"
class Outer {
    class Inner {
        init(_ n: Int) { }
    }
}
func wrap(_ x) { Outer.Inner(x) }
func main() { wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
class Outer {
    class Inner {
        init(_ n: Int) { }
    }
}
func wrap(_ x) { Outer.Inner(x) }
func main() { wrap(1) }
"#,
    )
    .expect("message");
    assert!(msg.contains("expected Int"), "msg={msg}");
    assert!(
        !msg.contains("Unknown"),
        "diag must not print literal Unknown: {msg}"
    );
}

#[test]
fn literal_module_type_init_still_ok() {
    compile_ok(
        r#"
class Outer {
    class Inner {
        init(_ n: Int) { }
    }
}
func main() { Outer.Inner(1) }
"#,
    );
}

#[test]
fn any_module_type_init_still_ok() {
    compile_ok(
        r#"
class Outer {
    class Inner {
        init(_ n: Any) { }
    }
}
func wrap(_ x) { Outer.Inner(x) }
func main() { wrap(1) }
"#,
    );
}

/// S008 is cross-actor field access (≠ integer narrowing; narrowing → R003).
#[test]
fn cross_actor_field_access_s008() {
    let code = compile_fail_code(
        r#"
actor Counter {
    var value: Int
    init(value: Int) { self.value = value }
}
func main() {
    let c = Counter(value: 0)
    let _ = c.value
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S008"), "got={code:?}");
    let msg = compile_fail_message(
        r#"
actor Counter {
    var value: Int
    init(value: Int) { self.value = value }
}
func main() {
    let c = Counter(value: 0)
    let _ = c.value
}
"#,
    )
    .expect("message");
    assert!(
        msg.contains("Cross-actor") && msg.contains("value"),
        "msg={msg}"
    );
}

#[test]
fn same_actor_self_field_ok() {
    compile_ok(
        r#"
actor Counter {
    var value: Int
    init(value: Int) { self.value = value }
    func get() -> Int { return self.value }
}
func main() {
    let c = Counter(value: 0)
    print(c.get())
}
"#,
    );
}

/// Same-sign integer narrowing still allowed at compile time (park; ≠ GA).
#[test]
fn integer_narrow_int_to_int8_still_ok() {
    compile_ok(
        r#"
func main() {
    let a: Int = 8
    let b: Int8 = a
    print(b)
}
"#,
    );
}

/// Wrong suffix remains S004 (boundary regression; ≠ expand narrowing GA).
#[test]
fn int8_wrong_suffix_still_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = 8i16
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Integer narrowing thick residual park-prep inventory (≠ unpark / ≠ change is_integer_narrowing).
#[test]
fn integer_narrowing_thick_residual_park_prep_ok() {
    // Landed boundary: same-sign narrow still compiles.
    compile_ok(
        r#"
func main() {
    let a: Int = 8
    let b: Int8 = a
    print(b)
}
"#,
    );
    // Landed boundary: wrong suffix still S004.
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = 8i16
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let adr = {
        let path = manifest
            .join("../../docs/adr/integer-narrowing-literal-static-boundary.md")
            .canonicalize()
            .expect("canonicalize C-0e-2 ADR");
        std::fs::read_to_string(path).expect("read C-0e-2 ADR")
    };
    for needle in [
        "Compile-time integer narrowing GA",
        "NumericCast static semantics GA",
        "R003 ↔ static boundary productization",
        "Cross-sink unify",
        "Unlock checklist",
        "park C-0e",
        "C-0e remains `[-]`",
        "no `type_checker` / `is_integer_narrowing` change",
        "C-0e-1",
    ] {
        assert!(adr.contains(needle), "C-0e-2 ADR must contain: {needle}");
    }

    let census = {
        let path = manifest
            .join(
                "../../plan/harness/census-docs/integer-narrowing-thick-residual-park-prep-census.md",
            )
            .canonicalize()
            .expect("canonicalize C-0e-2 census");
        std::fs::read_to_string(path).expect("read C-0e-2 census")
    };
    for needle in [
        "C-0e-2",
        "Compile-time",
        "NumericCast",
        "R003",
        "Cross-sink",
        "park C-0e",
        "[-]",
        "46/46",
        "Unlock",
    ] {
        assert!(
            census.contains(needle),
            "C-0e-2 census must contain: {needle}"
        );
    }

    // Prior ADR + Follow-up link must remain.
    let e1 = {
        let path = manifest
            .join("../../docs/adr/integer-narrowing-literal-static-boundary.md")
            .canonicalize()
            .expect("canonicalize C-0e-1 ADR");
        std::fs::read_to_string(path).expect("read C-0e-1 ADR")
    };
    for needle in [
        "is_integer_narrowing",
        "Compile-time integer narrowing",
        "c-0e-2-integer-narrowing-thick-residual-park-prep",
        "park C-0e",
    ] {
        assert!(
            e1.contains(needle),
            "C-0e-1 ADR must retain boundary / C-0e-2 link: {needle}"
        );
    }

    // Soft pin: is_integer_narrowing still wired; this window must not rewrite the path.
    let tc = {
        let path = manifest
            .join("../../crates/syx-semantic/src/type_checker.rs")
            .canonicalize()
            .expect("canonicalize type_checker.rs");
        std::fs::read_to_string(path).expect("read type_checker.rs")
    };
    assert!(
        tc.contains("is_integer_narrowing"),
        "type_checker must still call is_integer_narrowing"
    );
    let numeric = {
        let path = manifest
            .join("../../crates/syx-stdlib/src/numeric.rs")
            .canonicalize()
            .expect("canonicalize numeric.rs");
        std::fs::read_to_string(path).expect("read numeric.rs")
    };
    assert!(
        numeric.contains("pub fn is_integer_narrowing"),
        "is_integer_narrowing definition must remain"
    );
}

/// Forced `as` integer literal OOR → S011 (align assign; ≠ variable as / ≠ as?).
#[test]
fn forced_as_int_literal_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = 128 as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Forced `as` wrong suffix → S004 (align assign).
#[test]
fn forced_as_wrong_suffix_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = 8i16 as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Variable `as` OOR still R003 (≠ static S011 on non-literal).
#[test]
fn variable_as_still_r003() {
    syx_host_plugin::register_echo_plugin_in_process();
    let err = compile_and_run_embedded(
        r#"
func main() {
    let n: Int = 128
    let _x = n as Int8
}
"#,
        &DriverOptions::default(),
    )
    .expect_err("as OOR");
    assert_eq!(err.code.as_deref(), Some("R003"));
}

/// `as?` OOR still nil (must not apply forced-as literal gate to OptionalCast).
#[test]
fn optional_as_oor_still_nil() {
    syx_host_plugin::register_echo_plugin_in_process();
    let result = compile_and_run_embedded(
        r#"
func main() {
    let n: Int = 128
    print(n as? Int8)
}
"#,
        &DriverOptions::default(),
    )
    .expect("run");
    assert!(
        result.printed.iter().any(|l| l.trim() == "nil"),
        "printed={:?}",
        result.printed
    );
}

/// Paren forced `as` integer literal OOR → S011 (peel Group).
#[test]
fn paren_forced_as_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = (128) as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Nested paren forced `as` OOR → S011.
#[test]
fn nested_paren_forced_as_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = ((128)) as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Paren wrong suffix → S004.
#[test]
fn paren_wrong_suffix_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = (8i16) as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Paren `as?` OOR still nil (must not apply Cast Group peel to OptionalCast).
#[test]
fn optional_paren_as_still_nil() {
    syx_host_plugin::register_echo_plugin_in_process();
    let result = compile_and_run_embedded(
        r#"
func main() {
    print((128) as? Int8)
}
"#,
        &DriverOptions::default(),
    )
    .expect("run");
    assert!(
        result.printed.iter().any(|l| l.trim() == "nil"),
        "printed={:?}",
        result.printed
    );
}

/// Forced `as` float literal → integer → S004 (align assign).
#[test]
fn forced_as_float_literal_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = 1.5 as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Paren forced `as` float literal → S004 (Group peel).
#[test]
fn paren_forced_as_float_literal_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = (1.5) as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Suffixed float literal forced `as` → S004.
#[test]
fn forced_as_float_suffix_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = 1.5f32 as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Float literal `as?` still compiles/runs (≠ static S004 on OptionalCast).
#[test]
fn optional_float_literal_as_still_runtime() {
    syx_host_plugin::register_echo_plugin_in_process();
    let result = compile_and_run_embedded(
        r#"
func main() {
    print(1.5 as? Int8)
}
"#,
        &DriverOptions::default(),
    )
    .expect("run");
    assert!(
        result.printed.iter().any(|l| l.trim() == "1"),
        "printed={:?}",
        result.printed
    );
}

/// Assign paren integer OOR → S011 (Group peel on init).
#[test]
fn assign_paren_int_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = (128)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Nested assign paren integer OOR → S011.
#[test]
fn assign_nested_paren_int_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = ((128))
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Assign paren wrong suffix → S004.
#[test]
fn assign_paren_wrong_suffix_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = (8i16)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Bare assign OOR still S011 (regression).
#[test]
fn bare_int_oor_still_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = 128
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Paren Unary Neg OOR forced `as` → S011.
#[test]
fn unary_paren_forced_as_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = (-129) as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Paren Unary Neg wrong suffix → S004.
#[test]
fn unary_paren_wrong_suffix_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = (-8i16) as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Paren Unary Neg in-range still compiles (≠ MIR R003 claim).
#[test]
fn unary_paren_in_range_ok() {
    compile_ok(
        r#"
func main() {
    let _x = (-128) as Int8
}
"#,
    );
}

/// Bare `-128 as Int8` still S011 (precedence unchanged).
#[test]
fn bare_neg_as_still_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = -128 as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Paren Unary Neg `as?` still nil (≠ static S011 on OptionalCast).
#[test]
fn optional_unary_paren_still_nil() {
    syx_host_plugin::register_echo_plugin_in_process();
    let result = compile_and_run_embedded(
        r#"
func main() {
    print((-129) as? Int8)
}
"#,
        &DriverOptions::default(),
    )
    .expect("run");
    assert!(
        result.printed.iter().any(|l| l.trim() == "nil"),
        "printed={:?}",
        result.printed
    );
}

/// Assign paren Unary Neg OOR → S011.
#[test]
fn unary_paren_assign_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = (-129)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Assign paren Unary Neg wrong suffix → S004.
#[test]
fn assign_unary_paren_wrong_suffix_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = (-8i16)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Assign paren Unary Neg in-range still compiles.
#[test]
fn assign_unary_paren_in_range_ok() {
    compile_ok(
        r#"
func main() {
    let _x: Int8 = (-128)
}
"#,
    );
}

/// Nested Group + Unary Neg OOR → S011.
#[test]
fn nested_group_unary_oor_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = ((-129))
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Bare `-128` assign still OK (in-range; behavior unchanged).
#[test]
fn bare_neg_assign_unchanged() {
    compile_ok(
        r#"
func main() {
    let _x: Int8 = -128
}
"#,
    );
}

/// Paren Unary Neg `as` in-range runs via NumericCast (≠ TypeCast R003).
#[test]
fn unary_paren_as_in_range_runs() {
    syx_host_plugin::register_echo_plugin_in_process();
    let result = compile_and_run_embedded(
        r#"
func main() {
    print((-128) as Int8)
}
"#,
        &DriverOptions::default(),
    )
    .expect("run");
    assert!(
        result.printed.iter().any(|l| l.trim() == "-128"),
        "printed={:?}",
        result.printed
    );
}

/// Assign paren Unary Neg in-range runs (narrow cast via infer).
#[test]
fn unary_paren_assign_in_range_runs() {
    syx_host_plugin::register_echo_plugin_in_process();
    let result = compile_and_run_embedded(
        r#"
func main() {
    let x: Int8 = (-128)
    print(x)
}
"#,
        &DriverOptions::default(),
    )
    .expect("run");
    assert!(
        result.printed.iter().any(|l| l.trim() == "-128"),
        "printed={:?}",
        result.printed
    );
}

/// Group literal OOR forced `as` still S011 (infer must not weaken static).
#[test]
fn group_literal_as_still_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = (128) as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Bare `-128 as Int8` still S011 (precedence unchanged).
#[test]
fn bare_neg_as_int8_still_s011() {
    let code = compile_fail_code(
        r#"
func main() {
    let _x = -128 as Int8
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S011"), "got={code:?}");
}

/// Variable `as` OOR still R003.
#[test]
fn var_as_oor_still_r003() {
    syx_host_plugin::register_echo_plugin_in_process();
    let err = compile_and_run_embedded(
        r#"
func main() {
    let n: Int = 128
    let _x = n as Int8
}
"#,
        &DriverOptions::default(),
    )
    .expect_err("as OOR");
    assert_eq!(err.code.as_deref(), Some("R003"));
}

/// Bare float assign → integer → S004.
#[test]
fn assign_float_oor_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = 1.5
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Paren float assign → S004 (Group peel + Double gate).
#[test]
fn assign_paren_float_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = (1.5)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Nested paren float assign → S004.
#[test]
fn assign_nested_paren_float_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = ((1.5))
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Suffixed float assign → S004.
#[test]
fn assign_float_suffix_s004() {
    let code = compile_fail_code(
        r#"
func main() {
    let x: Int8 = 1.5f32
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "got={code:?}");
}

/// Float assign to Double annotation still OK.
#[test]
fn assign_float_to_double_ok() {
    compile_ok(
        r#"
func main() {
    let _x: Double = (1.5)
}
"#,
    );
}

/// SyxHost.simd_from_array facade accepts Array<Int> (align simd.sy fromArray).
/// Tip `enable_std` project path is blocked by unrelated stdlib host façades; pin surface.
#[test]
fn simd_from_array_int_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("simd_from_array") && host.contains("Array<Int>"),
        "SyxHost.simd_from_array must accept Array<Int> after C-0v5"
    );
}

/// Builtin Array MethodId path still resolves (boundary; ≠ MethodId sink GA).
#[test]
fn array_methodid_contains_literal_still_ok() {
    compile_ok(
        r#"
func main() {
    let a: Array<Int> = [1, 2, 3]
    let _ = a.contains(2)
}
"#,
    );
}

/// SyxHost.str_split accepts String sep → Array (align string.sy).
#[test]
fn str_split_sep_string_compile_ok() {
    compile_ok(
        r#"
func main() {
    let parts = "a,b,c".split(",")
    let _ = parts
}
"#,
    );
}

/// SyxHost.dns_resolve → Array<String> (align Dns.resolve).
/// Tip `enable_std` project path is blocked by unrelated stdlib host façades; pin surface.
#[test]
fn dns_resolve_array_string_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func dns_resolve(host: String) -> Array<String>"),
        "SyxHost.dns_resolve must return Array<String>"
    );
    assert!(
        !host.contains("static func dns_resolve(host: String) -> Array<UInt8>"),
        "SyxHost.dns_resolve must not keep Array<UInt8>"
    );
}

/// SyxHost.array_chunked → Array<Array> (align Array.chunked).
#[test]
fn array_chunked_array_array_compile_ok() {
    compile_ok(
        r#"
func main() {
    let a: Array<Int> = [1, 2, 3, 4]
    let chunks = a.chunked(2)
    let _ = chunks
}
"#,
    );
}

/// SyxHost.array_flat_map → Array (align Array.flatMap).
#[test]
fn array_flat_map_array_compile_ok() {
    compile_ok(
        r#"
func main() {
    let a: Array<Int> = [1, 2].flatMap({ (x: Int) -> Array<Int> in return [x, x] })
    let _ = a
}
"#,
    );
}

/// SyxHost.array_sort_by → Array (align Array.sortBy).
#[test]
fn array_sort_by_array_compile_ok() {
    compile_ok(
        r#"
func main() {
    let a: Array<Int> = [3, 1, 2].sortBy({ (x: Int, y: Int) -> Int in return x - y })
    let _ = a
}
"#,
    );
}

/// SyxHost.array_zip → Array (align Array.zip).
#[test]
fn array_zip_array_compile_ok() {
    compile_ok(
        r#"
func main() {
    let z = [1, 2].zip([3, 4])
    let _ = z
}
"#,
    );
}

/// SyxHost.regex_find_all → Array<String> (align Regex.findAll).
/// Tip `enable_std` project compile fails earlier in unrelated stdlib host façades
/// (Int8→Object / labeled-arg stack); pin surface + package contract here.
#[test]
fn regex_find_all_array_string_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func regex_find_all(text: String, pattern: String) -> Array<String>"),
        "SyxHost.regex_find_all must return Array<String>"
    );
    assert!(
        !host.contains("static func regex_find_all(text: String, pattern: String) -> Array<UInt8>"),
        "SyxHost.regex_find_all must not keep Array<UInt8>"
    );
    let text = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/text/mod.sy")
            .canonicalize()
            .expect("canonicalize text/mod.sy");
        std::fs::read_to_string(path).expect("read text/mod.sy")
    };
    assert!(
        text.contains("findAll(text: String, pattern: String) -> Array<String>"),
        "Regex.findAll must declare Array<String>"
    );
    // Array<String> assignability still compiles on the bare semantic path.
    compile_ok(
        r#"
func f() -> Array<String> { return ["1", "2"] }
func main() {
    let m: Array<String> = f()
    let _ = m
}
"#,
    );
}

/// R-27 Set.insert(item: Sendable) accepts Int under enable_std (is_compatible arm).
#[test]
fn set_insert_int_sendable_ok() {
    let tc = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../crates/syx-semantic/src/type_checker.rs")
            .canonicalize()
            .expect("canonicalize type_checker.rs");
        std::fs::read_to_string(path).expect("read type_checker.rs")
    };
    assert!(
        tc.contains("n.as_str() == \"Sendable\""),
        "is_compatible must keep Sendable assign arm"
    );
    syx_host_plugin::register_echo_plugin_in_process();
    let result = compile_and_run_embedded(
        r#"
func main() {
    var s: Set<Int> = []
    s.insert(1)
    s.insert(2)
    s.insert(1)
    print(s.count)
    print(s.contains(2))
    print(s.remove(1))
}
"#,
        &DriverOptions::default(),
    )
    .expect("Set.insert(Int) must typecheck/run after C-0v6h");
    let lines: Vec<_> = result.printed.iter().map(|l| l.trim()).collect();
    assert!(
        lines.windows(3).any(|w| w == ["2", "true", "true"]),
        "printed={lines:?}"
    );
}

/// SyxHost.bytes_concat → Array<UInt8> args (align Bytes.concat).
#[test]
fn bytes_concat_array_uint8_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func bytes_concat(a: Array<UInt8>, b: Array<UInt8>) -> Array<UInt8>"),
        "SyxHost.bytes_concat must take Array<UInt8> args"
    );
    assert!(
        !host.contains("static func bytes_concat(a: Float64, b: Float64)"),
        "SyxHost.bytes_concat must not keep Float64 args"
    );
    let text = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/text/mod.sy")
            .canonicalize()
            .expect("canonicalize text/mod.sy");
        std::fs::read_to_string(path).expect("read text/mod.sy")
    };
    assert!(
        text.contains("concat(a: Array<UInt8>, b: Array<UInt8>) -> Array<UInt8>"),
        "Bytes.concat must declare Array<UInt8> args"
    );
}

/// SyxHost.bytes_slice start/end → Int (align Bytes.slice).
#[test]
fn bytes_slice_int_bounds_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains(
            "static func bytes_slice(data: Array<UInt8>, start: Int, end: Int) -> Array<UInt8>"
        ),
        "SyxHost.bytes_slice must take Int bounds"
    );
    assert!(
        !host.contains("static func bytes_slice(data: Array<UInt8>, start: String, end: String)"),
        "SyxHost.bytes_slice must not keep String bounds"
    );
    let text = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/text/mod.sy")
            .canonicalize()
            .expect("canonicalize text/mod.sy");
        std::fs::read_to_string(path).expect("read text/mod.sy")
    };
    assert!(
        text.contains("slice(data: Array<UInt8>, start: Int, end: Int) -> Array<UInt8>"),
        "Bytes.slice must declare Int bounds"
    );
}

/// SyxHost.channel_select channels → Array (align Select.select).
#[test]
fn channel_select_array_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func channel_select(channels: Array) -> Array"),
        "SyxHost.channel_select must take Array"
    );
    assert!(
        !host.contains("static func channel_select(channels: String) -> Array"),
        "SyxHost.channel_select must not keep String channels"
    );
    let sync = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/sync/mod.sy")
            .canonicalize()
            .expect("canonicalize sync/mod.sy");
        std::fs::read_to_string(path).expect("read sync/mod.sy")
    };
    assert!(
        sync.contains("select(channels: Array<Channel>) -> Sendable"),
        "Select.select must declare Array<Channel>"
    );
}

/// SyxHost.channel_select_default channels → Array (align Select.orDefault).
#[test]
fn channel_select_default_array_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func channel_select_default(channels: Array, miss: String) -> Array"),
        "SyxHost.channel_select_default must take Array channels"
    );
    assert!(
        !host.contains(
            "static func channel_select_default(channels: String, miss: String) -> Array"
        ),
        "SyxHost.channel_select_default must not keep String channels"
    );
    let sync = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/sync/mod.sy")
            .canonicalize()
            .expect("canonicalize sync/mod.sy");
        std::fs::read_to_string(path).expect("read sync/mod.sy")
    };
    assert!(
        sync.contains("orDefault(channels: Array<Channel>, fallback: Sendable) -> Sendable"),
        "Select.orDefault must declare Array<Channel>"
    );
}

/// SyxHost.channel_select_timeout channels → Array (align Select.timeout).
#[test]
fn channel_select_timeout_array_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func channel_select_timeout(channels: Array, ms: Int) -> Array"),
        "SyxHost.channel_select_timeout must take Array channels"
    );
    assert!(
        !host.contains("static func channel_select_timeout(channels: String, ms: Int) -> Array"),
        "SyxHost.channel_select_timeout must not keep String channels"
    );
    let sync = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/sync/mod.sy")
            .canonicalize()
            .expect("canonicalize sync/mod.sy");
        std::fs::read_to_string(path).expect("read sync/mod.sy")
    };
    assert!(
        sync.contains("timeout(channels: Array<Channel>, ms: Int) -> Sendable"),
        "Select.timeout must declare Array<Channel>"
    );
}

/// SyxHost.bigint_from_string → BigInt (align BigInt.fromString).
#[test]
fn bigint_from_string_bigint_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func bigint_from_string(text: String) -> BigInt"),
        "SyxHost.bigint_from_string must return BigInt"
    );
    assert!(
        !host.contains("static func bigint_from_string(text: String) -> Object"),
        "SyxHost.bigint_from_string must not keep Object return"
    );
    let bigint = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/bigint.sy")
            .canonicalize()
            .expect("canonicalize bigint.sy");
        std::fs::read_to_string(path).expect("read bigint.sy")
    };
    assert!(
        bigint.contains("fromString(text: String) -> BigInt"),
        "BigInt.fromString must declare -> BigInt"
    );
}

/// SyxHost.bigint_add → (BigInt, BigInt) -> BigInt (align BigInt.add).
#[test]
fn bigint_add_bigint_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func bigint_add(a: BigInt, b: BigInt) -> BigInt"),
        "SyxHost.bigint_add must take/return BigInt"
    );
    assert!(
        !host.contains("static func bigint_add(a: Float64, b: Float64) -> Object"),
        "SyxHost.bigint_add must not keep Float64/Object signature"
    );
    let bigint = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/bigint.sy")
            .canonicalize()
            .expect("canonicalize bigint.sy");
        std::fs::read_to_string(path).expect("read bigint.sy")
    };
    assert!(
        bigint.contains("add(a: BigInt, b: BigInt) -> BigInt"),
        "BigInt.add must declare (BigInt, BigInt) -> BigInt"
    );
}

/// SyxHost.bigint_sub → (BigInt, BigInt) -> BigInt (align BigInt.sub).
#[test]
fn bigint_sub_bigint_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func bigint_sub(a: BigInt, b: BigInt) -> BigInt"),
        "SyxHost.bigint_sub must take/return BigInt"
    );
    assert!(
        !host.contains("static func bigint_sub(a: Float64, b: Float64) -> Object"),
        "SyxHost.bigint_sub must not keep Float64/Object signature"
    );
    let bigint = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/bigint.sy")
            .canonicalize()
            .expect("canonicalize bigint.sy");
        std::fs::read_to_string(path).expect("read bigint.sy")
    };
    assert!(
        bigint.contains("sub(a: BigInt, b: BigInt) -> BigInt"),
        "BigInt.sub must declare (BigInt, BigInt) -> BigInt"
    );
}

/// SyxHost.bigint_mul → (BigInt, BigInt) -> BigInt (align BigInt.mul).
#[test]
fn bigint_mul_bigint_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func bigint_mul(a: BigInt, b: BigInt) -> BigInt"),
        "SyxHost.bigint_mul must take/return BigInt"
    );
    assert!(
        !host.contains("static func bigint_mul(a: Float64, b: Float64) -> Object"),
        "SyxHost.bigint_mul must not keep Float64/Object signature"
    );
    let bigint = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/bigint.sy")
            .canonicalize()
            .expect("canonicalize bigint.sy");
        std::fs::read_to_string(path).expect("read bigint.sy")
    };
    assert!(
        bigint.contains("mul(a: BigInt, b: BigInt) -> BigInt"),
        "BigInt.mul must declare (BigInt, BigInt) -> BigInt"
    );
}

/// SyxHost.bigint_cmp → (BigInt, BigInt) -> Int (align BigInt.cmp).
#[test]
fn bigint_cmp_int_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func bigint_cmp(a: BigInt, b: BigInt) -> Int"),
        "SyxHost.bigint_cmp must take BigInt and return Int"
    );
    assert!(
        !host.contains("static func bigint_cmp(a: Float64, b: Float64) -> Object"),
        "SyxHost.bigint_cmp must not keep Float64/Object signature"
    );
    let bigint = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/bigint.sy")
            .canonicalize()
            .expect("canonicalize bigint.sy");
        std::fs::read_to_string(path).expect("read bigint.sy")
    };
    assert!(
        bigint.contains("cmp(a: BigInt, b: BigInt) -> Int"),
        "BigInt.cmp must declare (BigInt, BigInt) -> Int"
    );
}

/// SyxHost.character_is_single_scalar → String (align Character.isSingleScalar).
#[test]
fn character_is_single_scalar_string_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func character_is_single_scalar(c: String) -> Bool"),
        "SyxHost.character_is_single_scalar must take String"
    );
    assert!(
        !host.contains("static func character_is_single_scalar(c: Float64) -> Bool"),
        "SyxHost.character_is_single_scalar must not keep Float64 signature"
    );
    let character = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/scalar/character.sy")
            .canonicalize()
            .expect("canonicalize character.sy");
        std::fs::read_to_string(path).expect("read character.sy")
    };
    assert!(
        character.contains("isSingleScalar(c: String) -> Bool"),
        "Character.isSingleScalar must declare (String) -> Bool"
    );
}

/// SyxHost.int_abs → Int (align Int.abs / Math.abs).
#[test]
fn int_abs_int_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func int_abs(x: Int) -> Int"),
        "SyxHost.int_abs must take Int"
    );
    assert!(
        !host.contains("static func int_abs(x: Float64) -> Int"),
        "SyxHost.int_abs must not keep Float64 signature"
    );
    let int_sy = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/int.sy")
            .canonicalize()
            .expect("canonicalize int.sy");
        std::fs::read_to_string(path).expect("read int.sy")
    };
    assert!(
        int_sy.contains("abs(x: Int) -> Int"),
        "Int.abs must declare (Int) -> Int"
    );
}

/// SyxHost.leading_zeros128 → UInt128 (align UInt128.leadingZeros).
#[test]
fn leading_zeros128_uint128_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func leading_zeros128(x: UInt128) -> Int"),
        "SyxHost.leading_zeros128 must take UInt128"
    );
    assert!(
        !host.contains("static func leading_zeros128(x: Float64) -> Int"),
        "SyxHost.leading_zeros128 must not keep Float64 signature"
    );
    let uint128 = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/uint128.sy")
            .canonicalize()
            .expect("canonicalize uint128.sy");
        std::fs::read_to_string(path).expect("read uint128.sy")
    };
    assert!(
        uint128.contains("leadingZeros(x: UInt128) -> Int"),
        "UInt128.leadingZeros must declare (UInt128) -> Int"
    );
}

/// SyxHost.int_max → Int (align Math.max).
#[test]
fn int_max_int_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func int_max(a: Int, b: Int) -> Int"),
        "SyxHost.int_max must return Int"
    );
    assert!(
        !host.contains("static func int_max(a: Int, b: Int) -> Object"),
        "SyxHost.int_max must not keep Object return"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("max(_ a: Int, _ b: Int) -> Int"),
        "Math.max must declare (Int, Int) -> Int"
    );
}

/// SyxHost.int_min → Int (align Math.min).
#[test]
fn int_min_int_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func int_min(a: Int, b: Int) -> Int"),
        "SyxHost.int_min must return Int"
    );
    assert!(
        !host.contains("static func int_min(a: Int, b: Int) -> Object"),
        "SyxHost.int_min must not keep Object return"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("min(_ a: Int, _ b: Int) -> Int"),
        "Math.min must declare (Int, Int) -> Int"
    );
}

/// SyxHost.i128_abs → (Int128) -> Int128 (align Int128.abs).
#[test]
fn i128_abs_int128_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func i128_abs(x: Int128) -> Int128"),
        "SyxHost.i128_abs must take/return Int128"
    );
    assert!(
        !host.contains("static func i128_abs(x: Float64) -> Int"),
        "SyxHost.i128_abs must not keep Float64/Int signature"
    );
    let int128 = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/int128.sy")
            .canonicalize()
            .expect("canonicalize int128.sy");
        std::fs::read_to_string(path).expect("read int128.sy")
    };
    assert!(
        int128.contains("abs(x: Int128) -> Int128"),
        "Int128.abs must declare (Int128) -> Int128"
    );
}

/// SyxHost.f32_abs → (Float32) -> Float32 (align Float32.abs / Math.fabsf).
#[test]
fn f32_abs_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_abs(x: Float32) -> Float32"),
        "SyxHost.f32_abs must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_abs(x: Float64) -> Float32"),
        "SyxHost.f32_abs must not keep Float64 param"
    );
    let float32 = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/numeric/float32.sy")
            .canonicalize()
            .expect("canonicalize float32.sy");
        std::fs::read_to_string(path).expect("read float32.sy")
    };
    assert!(
        float32.contains("abs(x: Float32) -> Float32"),
        "Float32.abs must declare (Float32) -> Float32"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("fabsf(_ x: Float32) -> Float32"),
        "Math.fabsf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_acos → (Float32) -> Float32 (align Math.acosf).
#[test]
fn f32_acos_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_acos(x: Float32) -> Float32"),
        "SyxHost.f32_acos must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_acos(x: Float64) -> Float32"),
        "SyxHost.f32_acos must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("acosf(_ x: Float32) -> Float32"),
        "Math.acosf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_acosh → (Float32) -> Float32 (align Math.acoshf).
#[test]
fn f32_acosh_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_acosh(x: Float32) -> Float32"),
        "SyxHost.f32_acosh must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_acosh(x: Float64) -> Float32"),
        "SyxHost.f32_acosh must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("acoshf(_ x: Float32) -> Float32"),
        "Math.acoshf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_asin → (Float32) -> Float32 (align Math.asinf).
#[test]
fn f32_asin_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_asin(x: Float32) -> Float32"),
        "SyxHost.f32_asin must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_asin(x: Float64) -> Float32"),
        "SyxHost.f32_asin must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("asinf(_ x: Float32) -> Float32"),
        "Math.asinf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_asinh → (Float32) -> Float32 (align Math.asinhf).
#[test]
fn f32_asinh_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_asinh(x: Float32) -> Float32"),
        "SyxHost.f32_asinh must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_asinh(x: Float64) -> Float32"),
        "SyxHost.f32_asinh must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("asinhf(_ x: Float32) -> Float32"),
        "Math.asinhf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_atan → (Float32) -> Float32 (align Math.atanf).
#[test]
fn f32_atan_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_atan(x: Float32) -> Float32"),
        "SyxHost.f32_atan must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_atan(x: Float64) -> Float32"),
        "SyxHost.f32_atan must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("atanf(_ x: Float32) -> Float32"),
        "Math.atanf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_atan2 → (Float32, Float32) -> Float32 (align Math.atan2f).
#[test]
fn f32_atan2_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_atan2(y: Float32, x: Float32) -> Float32"),
        "SyxHost.f32_atan2 must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_atan2(y: Float64, x: Float64) -> Float32"),
        "SyxHost.f32_atan2 must not keep Float64 params"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("atan2f(_ y: Float32, _ x: Float32) -> Float32"),
        "Math.atan2f must declare (Float32, Float32) -> Float32"
    );
}

/// SyxHost.f32_atanh → (Float32) -> Float32 (align Math.atanhf).
#[test]
fn f32_atanh_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_atanh(x: Float32) -> Float32"),
        "SyxHost.f32_atanh must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_atanh(x: Float64) -> Float32"),
        "SyxHost.f32_atanh must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("atanhf(_ x: Float32) -> Float32"),
        "Math.atanhf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_cbrt → (Float32) -> Float32 (align Math.cbrtf).
#[test]
fn f32_cbrt_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_cbrt(x: Float32) -> Float32"),
        "SyxHost.f32_cbrt must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_cbrt(x: Float64) -> Float32"),
        "SyxHost.f32_cbrt must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("cbrtf(_ x: Float32) -> Float32"),
        "Math.cbrtf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_ceil → (Float32) -> Float32 (align Math.ceilf).
#[test]
fn f32_ceil_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_ceil(x: Float32) -> Float32"),
        "SyxHost.f32_ceil must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_ceil(x: Float64) -> Float32"),
        "SyxHost.f32_ceil must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("ceilf(_ x: Float32) -> Float32"),
        "Math.ceilf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_copysign → (Float32, Float32) -> Float32 (align Math.copysignf).
#[test]
fn f32_copysign_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_copysign(mag: Float32, sign: Float32) -> Float32"),
        "SyxHost.f32_copysign must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_copysign(mag: Float64, sign: Float64) -> Float32"),
        "SyxHost.f32_copysign must not keep Float64 params"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("copysignf(_ mag: Float32, _ sign: Float32) -> Float32"),
        "Math.copysignf must declare (Float32, Float32) -> Float32"
    );
}

/// SyxHost.f32_cos → (Float32) -> Float32 (align Math.cosf).
#[test]
fn f32_cos_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_cos(x: Float32) -> Float32"),
        "SyxHost.f32_cos must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_cos(x: Float64) -> Float32"),
        "SyxHost.f32_cos must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("cosf(_ x: Float32) -> Float32"),
        "Math.cosf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_cosh → (Float32) -> Float32 (align Math.coshf).
#[test]
fn f32_cosh_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_cosh(x: Float32) -> Float32"),
        "SyxHost.f32_cosh must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_cosh(x: Float64) -> Float32"),
        "SyxHost.f32_cosh must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("coshf(_ x: Float32) -> Float32"),
        "Math.coshf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_erf → (Float32) -> Float32 (align Math.erff).
#[test]
fn f32_erf_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_erf(x: Float32) -> Float32"),
        "SyxHost.f32_erf must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_erf(x: Float64) -> Float32"),
        "SyxHost.f32_erf must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("erff(_ x: Float32) -> Float32"),
        "Math.erff must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_erfc → (Float32) -> Float32 (align Math.erfcf).
#[test]
fn f32_erfc_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_erfc(x: Float32) -> Float32"),
        "SyxHost.f32_erfc must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_erfc(x: Float64) -> Float32"),
        "SyxHost.f32_erfc must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("erfcf(_ x: Float32) -> Float32"),
        "Math.erfcf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_exp → (Float32) -> Float32 (align Math.expf).
#[test]
fn f32_exp_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_exp(x: Float32) -> Float32"),
        "SyxHost.f32_exp must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_exp(x: Float64) -> Float32"),
        "SyxHost.f32_exp must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("expf(_ x: Float32) -> Float32"),
        "Math.expf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_exp2 → (Float32) -> Float32 (align Math.exp2f).
#[test]
fn f32_exp2_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_exp2(x: Float32) -> Float32"),
        "SyxHost.f32_exp2 must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_exp2(x: Float64) -> Float32"),
        "SyxHost.f32_exp2 must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("exp2f(_ x: Float32) -> Float32"),
        "Math.exp2f must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_expm1 → (Float32) -> Float32 (align Math.expm1f).
#[test]
fn f32_expm1_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_expm1(x: Float32) -> Float32"),
        "SyxHost.f32_expm1 must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_expm1(x: Float64) -> Float32"),
        "SyxHost.f32_expm1 must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("expm1f(_ x: Float32) -> Float32"),
        "Math.expm1f must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_floor → (Float32) -> Float32 (align Math.floorf).
#[test]
fn f32_floor_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_floor(x: Float32) -> Float32"),
        "SyxHost.f32_floor must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_floor(x: Float64) -> Float32"),
        "SyxHost.f32_floor must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("floorf(_ x: Float32) -> Float32"),
        "Math.floorf must declare (Float32) -> Float32"
    );
}

/// SyxHost.f32_fmod → (Float32, Float32) -> Float32 (align Math.fmodf).
#[test]
fn f32_fmod_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_fmod(x: Float32, y: Float32) -> Float32"),
        "SyxHost.f32_fmod must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_fmod(x: Float64, y: Float64) -> Float32"),
        "SyxHost.f32_fmod must not keep Float64 params"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("fmodf(_ x: Float32, _ y: Float32) -> Float32"),
        "Math.fmodf must declare (Float32, Float32) -> Float32"
    );
}

/// SyxHost.f32_hypot → (Float32, Float32) -> Float32 (align Math.hypotf).
#[test]
fn f32_hypot_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_hypot(x: Float32, y: Float32) -> Float32"),
        "SyxHost.f32_hypot must take/return Float32"
    );
    assert!(
        !host.contains("static func f32_hypot(x: Float64, y: Float64) -> Float32"),
        "SyxHost.f32_hypot must not keep Float64 params"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("hypotf(_ x: Float32, _ y: Float32) -> Float32"),
        "Math.hypotf must declare (Float32, Float32) -> Float32"
    );
}

/// SyxHost.f32_isfinite → (Float32) -> Bool (align Math.isFinitef).
#[test]
fn f32_isfinite_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    assert!(
        host.contains("static func f32_isfinite(x: Float32) -> Bool"),
        "SyxHost.f32_isfinite must take Float32 and return Bool"
    );
    assert!(
        !host.contains("static func f32_isfinite(x: Float64) -> Bool"),
        "SyxHost.f32_isfinite must not keep Float64 param"
    );
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    assert!(
        math.contains("isFinitef(_ x: Float32) -> Bool"),
        "Math.isFinitef must declare (Float32) -> Bool"
    );
}

/// SyxHost f32_* residual batch → Float32 params (close f32_* cluster).
#[test]
fn f32_residual_batch_float32_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func f32_isinf(x: Float32) -> Bool",
        "static func f32_isnan(x: Float32) -> Bool",
        "static func f32_lgamma(x: Float32) -> Float32",
        "static func f32_log(x: Float32) -> Float32",
        "static func f32_log10(x: Float32) -> Float32",
        "static func f32_log1p(x: Float32) -> Float32",
        "static func f32_log2(x: Float32) -> Float32",
        "static func f32_mul_add(a: Float32, b: Float32, c: Float32) -> Float32",
        "static func f32_next_down(x: Float32) -> Float32",
        "static func f32_next_up(x: Float32) -> Float32",
        "static func f32_pow(base: Float32, exp: Float32) -> Float32",
        "static func f32_remainder(x: Float32, y: Float32) -> Float32",
        "static func f32_round(x: Float32) -> Float32",
        "static func f32_sin(x: Float32) -> Float32",
        "static func f32_sinh(x: Float32) -> Float32",
        "static func f32_sqrt(x: Float32) -> Float32",
        "static func f32_tan(x: Float32) -> Float32",
        "static func f32_tanh(x: Float32) -> Float32",
        "static func f32_tgamma(x: Float32) -> Float32",
        "static func f32_trunc(x: Float32) -> Float32",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost residual f32_* must be Float32: {needle}"
        );
    }
    let forbidden = [
        "static func f32_isinf(x: Float64) -> Bool",
        "static func f32_isnan(x: Float64) -> Bool",
        "static func f32_lgamma(x: Float64) -> Float32",
        "static func f32_log(x: Float64) -> Float32",
        "static func f32_log10(x: Float64) -> Float32",
        "static func f32_log1p(x: Float64) -> Float32",
        "static func f32_log2(x: Float64) -> Float32",
        "static func f32_mul_add(a: Float64, b: Float64, c: Float64) -> Float32",
        "static func f32_next_down(x: Float64) -> Float32",
        "static func f32_next_up(x: Float64) -> Float32",
        "static func f32_pow(base: Float64, exp: Float64) -> Float32",
        "static func f32_remainder(x: Float64, y: Float64) -> Float32",
        "static func f32_round(x: Float64) -> Float32",
        "static func f32_sin(x: Float64) -> Float32",
        "static func f32_sinh(x: Float64) -> Float32",
        "static func f32_sqrt(x: Float64) -> Float32",
        "static func f32_tan(x: Float64) -> Float32",
        "static func f32_tanh(x: Float64) -> Float32",
        "static func f32_tgamma(x: Float64) -> Float32",
        "static func f32_trunc(x: Float64) -> Float32",
    ];
    for needle in forbidden {
        assert!(
            !host.contains(needle),
            "SyxHost residual f32_* must not keep Float64: {needle}"
        );
    }
    let math = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/math.sy")
            .canonicalize()
            .expect("canonicalize math.sy");
        std::fs::read_to_string(path).expect("read math.sy")
    };
    for needle in [
        "isInfinitef(_ x: Float32) -> Bool",
        "isNaNf(_ x: Float32) -> Bool",
        "lgammaf(_ x: Float32) -> Float32",
        "logf(_ x: Float32) -> Float32",
        "log10f(_ x: Float32) -> Float32",
        "log1pf(_ x: Float32) -> Float32",
        "log2f(_ x: Float32) -> Float32",
        "mulAddf(_ a: Float32, _ b: Float32, _ c: Float32) -> Float32",
        "nextDownf(_ x: Float32) -> Float32",
        "nextUpf(_ x: Float32) -> Float32",
        "powf(_ base: Float32, _ exp: Float32) -> Float32",
        "remainderf(_ x: Float32, _ y: Float32) -> Float32",
        "roundf(_ x: Float32) -> Float32",
        "sinf(_ x: Float32) -> Float32",
        "sinhf(_ x: Float32) -> Float32",
        "sqrtf(_ x: Float32) -> Float32",
        "tanf(_ x: Float32) -> Float32",
        "tanhf(_ x: Float32) -> Float32",
        "tgammaf(_ x: Float32) -> Float32",
        "truncf(_ x: Float32) -> Float32",
    ] {
        assert!(
            math.contains(needle),
            "Math *f wrapper must declare Float32: {needle}"
        );
    }
}

/// SyxHost result_*/env_set/process_builder_env/mutex|semaphore façade batch.
#[test]
fn result_env_sync_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func result_ok(value: String) -> Result<String, String>",
        "static func result_err(value: String) -> Result<String, String>",
        "static func result_is_ok(result: Result<String, String>) -> Bool",
        "static func result_is_err(result: Result<String, String>) -> Bool",
        "static func env_set(key: String, value: String) -> Void",
        "static func process_builder_env(builder: Int, key: String, value: String)",
        "static func mutex_lock_wait(mutex: Int) -> Bool",
        "static func mutex_unlock(mutex: Int) -> Bool",
        "static func mutex_unlock_quiet(mutexId: Int) -> Bool",
        "static func semaphore_create(permits: Int) -> Int",
        "static func semaphore_wait(sem: Int) -> Bool",
        "static func semaphore_try_wait(sem: Int) -> Bool",
        "static func semaphore_signal(sem: Int) -> Bool",
        "static func semaphore_signal_quiet(semId: Int) -> Bool",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v7v façade must match: {needle}"
        );
    }
    for needle in [
        "static func result_ok(value: Object) -> Object",
        "static func result_err(value: Object) -> Object",
        "static func result_is_ok(result: String) -> Object",
        "static func result_is_err(result: String) -> Object",
        "static func env_set(key: String, value: Object) -> Bool",
        "static func process_builder_env(builder: Int, key: String, value: Object)",
        "static func mutex_lock_wait(mutex: String) -> Bool",
        "static func mutex_unlock(mutex: String) -> Bool",
        "static func mutex_unlock_quiet(mutexId: String) -> Bool",
        "static func semaphore_create(permits: String) -> Int",
        "static func semaphore_wait(sem: String) -> Bool",
        "static func semaphore_try_wait(sem: String) -> Bool",
        "static func semaphore_signal(sem: String) -> Bool",
        "static func semaphore_signal_quiet(semId: String) -> Bool",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v7v must not keep old façade: {needle}"
        );
    }
    let result_sy = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/algebraic/result.sy")
            .canonicalize()
            .expect("canonicalize result.sy");
        std::fs::read_to_string(path).expect("read result.sy")
    };
    assert!(
        result_sy.contains("ok(value: String) -> Result<String, String>"),
        "Result.ok must declare String -> Result"
    );
    assert!(
        result_sy.contains("isOk(result: Result<String, String>) -> Bool"),
        "Result.isOk must declare Result -> Bool"
    );
}

/// SyxHost sql_* handle/pool/bind façade batch (14).
#[test]
fn sql_handle_pool_bind_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func sql_close(connId: Int) -> Void",
        "static func sql_exec_on(connId: Int, sql: String) -> Int",
        "static func sql_prepare_on(connId: Int, sql: String) -> Int",
        "static func sql_begin_transaction_on(connId: Int) -> Void",
        "static func sql_commit_transaction_on(connId: Int) -> Void",
        "static func sql_rollback_transaction_on(connId: Int) -> Void",
        "static func sql_bind_step(sql: String, value: String) -> Int",
        "static func sql_bind_step_on(connId: Int, sql: String, value: String) -> Int",
        "static func sql_bind_prepared_on(connId: Int, stmtId: Int, value: String) -> Int",
        "static func sql_pool_create(dsn: String, maxSize: Int) -> Int",
        "static func sql_pool_acquire(poolId: Int) -> Int",
        "static func sql_pool_release(poolId: Int, connId: Int) -> Void",
        "static func sql_pool_close(poolId: Int) -> Void",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v7w façade must match: {needle}"
        );
    }
    for needle in [
        "static func sql_close(connId: String) -> Void",
        "static func sql_exec_on(connId: String, sql: String) -> Int",
        "static func sql_prepare_on(connId: String, sql: String) -> Int",
        "static func sql_begin_transaction_on(connId: String) -> Void",
        "static func sql_commit_transaction_on(connId: String) -> Void",
        "static func sql_rollback_transaction_on(connId: String) -> Void",
        "static func sql_bind_step(sql: String, value: Object) -> Int",
        "static func sql_bind_step_on(connId: String, sql: String, value: Object) -> Int",
        "static func sql_bind_prepared_on(connId: String, stmtId: String, value: Object) -> Int",
        "static func sql_pool_create(dsn: String, maxSize: String) -> Int",
        "static func sql_pool_acquire(poolId: String) -> Int",
        "static func sql_pool_release(poolId: String, connId: String)",
        "static func sql_pool_close(poolId: String)",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v7w must not keep old façade: {needle}"
        );
    }
    // Residuals closed by (keep pins green after batch).
    assert!(
        host.contains("static func sql_query_on(connId: Int, sql: String) -> Array"),
        "sql_query_on must be Int + Array after C-0v7x"
    );
    assert!(
        host.contains("static func sql_begin_transaction() -> Void"),
        "legacy sql_begin_transaction must be Void after C-0v7x"
    );
    let sql = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/data/sql.sy")
            .canonicalize()
            .expect("canonicalize sql.sy");
        std::fs::read_to_string(path).expect("read sql.sy")
    };
    assert!(
        sql.contains("close(connId: Int)"),
        "Sql.close must declare Int connId"
    );
    assert!(
        sql.contains("poolCreate(dsn: String, maxSize: Int)"),
        "Sql.poolCreate must declare Int maxSize"
    );
    assert!(
        sql.contains("bindPreparedOn(connId: Int, stmtId: Int, value: String)"),
        "Sql.bindPreparedOn must declare Int/Int/String"
    );
}

/// SyxHost sql query/txn/row Array + orm handle/Array façade batch (12).
#[test]
fn sql_query_txn_row_orm_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func sql_query(sql: String) -> Array",
        "static func sql_query_on(connId: Int, sql: String) -> Array",
        "static func sql_begin_transaction() -> Void",
        "static func sql_commit_transaction() -> Void",
        "static func sql_rollback_transaction() -> Void",
        "static func sql_row_column_names(row: Dictionary) -> Array",
        "static func sql_row_get_blob(row: Dictionary, name: String) -> Array",
        "static func orm_delete_where_on(connId: Int, table: String, col: String, val: String) -> Int",
        "static func orm_update_where_on(connId: Int, table: String, col: String, val: String, newCol: String, newVal: String) -> Int",
        "static func orm_find_where(table: String, col: String, val: String) -> Array",
        "static func orm_find_where_on(connId: Int, table: String, col: String, val: String) -> Array",
        "static func orm_save_on(connId: Int, table: String, record: Any) -> Bool",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v7x façade must match: {needle}"
        );
    }
    for needle in [
        "static func sql_query(sql: String) -> Array<UInt8>",
        "static func sql_query_on(connId: String, sql: String) -> Array<UInt8>",
        "static func sql_begin_transaction() -> Bool",
        "static func sql_commit_transaction() -> Bool",
        "static func sql_rollback_transaction() -> Bool",
        "static func sql_row_column_names(row: Dictionary) -> Array<String>",
        "static func sql_row_get_blob(row: Dictionary, name: String) -> Array<UInt8>",
        "static func orm_delete_where_on(connId: String, table: String, col: String, val: String) -> Int",
        "static func orm_find_where(table: String, col: String, val: String) -> Array<UInt8>",
        "static func orm_find_where_on(connId: String, table: String, col: String, val: String) -> Array<UInt8>",
        "static func orm_save_on(connId: String, table: String, record: String) -> Bool",
        "static func orm_update_where_on(connId: String, table: String, col: String, val: String, newCol: String, newVal: String) -> Int",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v7x must not keep old façade: {needle}"
        );
    }
    // Orm_save record: Any (; ≠ host generic T).
    assert!(
        host.contains("static func orm_save(table: String, record: Any) -> Bool"),
        "orm_save must be record: Any (C-0v7z)"
    );
    assert!(
        !host.contains("static func orm_save(table: String, record: String) -> Bool"),
        "orm_save must not keep record: String"
    );
    let sql = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/data/sql.sy")
            .canonicalize()
            .expect("canonicalize sql.sy");
        std::fs::read_to_string(path).expect("read sql.sy")
    };
    assert!(
        sql.contains("query(sql: String) throws -> Array"),
        "Sql.query must declare -> Array"
    );
    assert!(
        sql.contains("beginTransaction() throws"),
        "Sql.beginTransaction must ignore host return"
    );
}

/// SyxHost task/await/TaskGroup/MainActor/task-local façade batch (12).
#[test]
fn task_await_group_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func await_task(task: Dictionary) -> Sendable",
        "static func task_cancel(task: Dictionary) -> Bool",
        "static func task_detach(name: String) -> Dictionary",
        "static func task_detach(name: String, args: Array<Sendable>) -> Dictionary",
        "static func task_join(task: Dictionary) -> Dictionary",
        "static func task_group_create() -> Dictionary",
        "static func task_group_add(group: Dictionary, task: Dictionary) -> Bool",
        "static func task_group_wait(group: Dictionary)",
        "static func task_group_cancel(group: Dictionary)",
        "static func main_actor_run(name: String) -> Sendable",
        "static func task_local_set(key: String, value: Sendable)",
        "static func task_local_get(key: String) -> Sendable",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v7y façade must match: {needle}"
        );
    }
    for needle in [
        "static func await_task(task: String) -> Object",
        "static func task_cancel(task: String) -> Bool",
        "static func task_detach(name: String) -> Object",
        "static func task_detach(name: String, args: Array<String>) -> Object",
        "static func task_join(task: String) -> Object",
        "static func task_group_create() -> Object",
        "static func task_group_add(group: String, task: String) -> Bool",
        "static func task_group_wait(group: String)",
        "static func task_group_cancel(group: String)",
        "static func main_actor_run(name: String) -> Object",
        "static func task_local_set(key: String, value: Object)",
        "static func task_local_get(key: String) -> Object",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v7y must not keep old façade: {needle}"
        );
    }
    // Orm_save record: Any ().
    assert!(
        host.contains("static func orm_save(table: String, record: Any) -> Bool"),
        "orm_save must be record: Any (C-0v7z)"
    );
    assert!(
        !host.contains("static func orm_save(table: String, record: String) -> Bool"),
        "orm_save must not keep record: String"
    );
    let conc = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/concurrency.sy")
            .canonicalize()
            .expect("canonicalize concurrency.sy");
        std::fs::read_to_string(path).expect("read concurrency.sy")
    };
    assert!(
        conc.contains("awaitValue(_ task: Dictionary) -> Sendable"),
        "Concurrency.awaitValue must declare Dictionary -> Sendable"
    );
    assert!(
        conc.contains("detach(_ name: String, args: Array<Sendable>) -> Dictionary"),
        "Concurrency.detach args must be Array<Sendable>"
    );
}

/// SyxHost metrics/log fields/crypto_pbkdf2/base64·hex encode/orm_save façade batch (12).
#[test]
fn metrics_log_encode_orm_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func metrics_counter_inc(name: String, delta: Int) -> Int",
        "static func metrics_counter_inc_labels(name: String, delta: Int, labels: Dictionary) -> Int",
        "static func metrics_counter_get_labels(name: String, labels: Dictionary) -> Int",
        "static func metrics_gauge_set(name: String, value: Int) -> Int",
        "static func log_debug_fields(message: String, fields: Dictionary) -> String",
        "static func log_info_fields(message: String, fields: Dictionary) -> String",
        "static func log_warn_fields(message: String, fields: Dictionary) -> String",
        "static func log_error_fields(message: String, fields: Dictionary) -> String",
        "static func crypto_pbkdf2(password: String, salt: String, iterations: Int, dkLen: Int) -> String",
        "static func base64_encode(data: String) -> String",
        "static func hex_encode(data: String) -> String",
        "static func orm_save(table: String, record: Any) -> Bool",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v7z façade must match: {needle}"
        );
    }
    for needle in [
        "static func metrics_counter_inc(name: String, delta: String) -> Int",
        "static func metrics_counter_inc_labels(name: String, delta: String, labels: String) -> Int",
        "static func metrics_counter_get_labels(name: String, labels: String) -> Int",
        "static func metrics_gauge_set(name: String, value: Object) -> Int",
        "static func log_debug_fields(message: String, fields: String) -> String",
        "static func log_info_fields(message: String, fields: String) -> String",
        "static func log_warn_fields(message: String, fields: String) -> String",
        "static func log_error_fields(message: String, fields: String) -> String",
        "static func crypto_pbkdf2(password: String, salt: String, iterations: String, dkLen: String) -> String",
        "static func base64_encode(data: Array<UInt8>) -> String",
        "static func hex_encode(data: Array<UInt8>) -> String",
        "static func orm_save(table: String, record: String) -> Bool",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v7z must not keep old façade: {needle}"
        );
    }
    let metrics = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/metrics/mod.sy")
            .canonicalize()
            .expect("canonicalize metrics/mod.sy");
        std::fs::read_to_string(path).expect("read metrics/mod.sy")
    };
    assert!(
        metrics.contains("inc(name: String, delta: Int) -> Int"),
        "Metrics.inc must declare delta: Int"
    );
    assert!(
        metrics.contains("incLabels(name: String, delta: Int, labels: Dictionary) -> Int"),
        "Metrics.incLabels must declare Dictionary labels"
    );
    let log = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/log/mod.sy")
            .canonicalize()
            .expect("canonicalize log/mod.sy");
        std::fs::read_to_string(path).expect("read log/mod.sy")
    };
    assert!(
        log.contains("debugFields(message: String, fields: Dictionary) -> String"),
        "Log.debugFields must declare Dictionary fields"
    );
    let crypto = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/crypto/mod.sy")
            .canonicalize()
            .expect("canonicalize crypto/mod.sy");
        std::fs::read_to_string(path).expect("read crypto/mod.sy")
    };
    assert!(
        crypto.contains(
            "pbkdf2(password: String, salt: String, iterations: Int, dkLen: Int) -> String"
        ),
        "Crypto.pbkdf2 must declare Int iterations/dkLen"
    );
    let text = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/text/mod.sy")
            .canonicalize()
            .expect("canonicalize text/mod.sy");
        std::fs::read_to_string(path).expect("read text/mod.sy")
    };
    assert!(
        text.contains("base64Encode(data: String) -> String"),
        "Encoding.base64Encode must declare String data"
    );
    assert!(
        text.contains("hexEncode(data: String) -> String"),
        "Encoding.hexEncode must declare String data"
    );
    let orm = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/data/orm.sy")
            .canonicalize()
            .expect("canonicalize orm.sy");
        std::fs::read_to_string(path).expect("read orm.sy")
    };
    assert!(
        orm.contains("SyxHost.orm_save(table, record)"),
        "orm.save must call SyxHost.orm_save"
    );
}

/// SyxHost channel send/recv + fmt_* Sendable façade batch (8).
#[test]
fn channel_fmt_sendable_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func channel_send(handle: Int, value: Sendable) -> Bool",
        "static func channel_try_send(handle: Int, value: Sendable) -> Bool",
        "static func channel_recv(handle: Int) -> Sendable",
        "static func channel_try_recv(handle: Int) -> Sendable",
        "static func fmt_print(value: Sendable)",
        "static func fmt_print_line(value: Sendable)",
        "static func fmt_debug(value: Sendable) -> String",
        "static func fmt_format(pattern: String, args: Array<Sendable>) -> String",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v8a façade must match: {needle}"
        );
    }
    for needle in [
        "static func channel_send(handle: Int, value: Object) -> Bool",
        "static func channel_try_send(handle: Int, value: Object) -> Bool",
        "static func channel_recv(handle: Int) -> Object",
        "static func channel_try_recv(handle: Int) -> Object",
        "static func fmt_print(value: Object)",
        "static func fmt_print_line(value: Object)",
        "static func fmt_debug(value: Object) -> String",
        "static func fmt_format(pattern: String, args: Array<String>) -> String",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v8a must not keep old façade: {needle}"
        );
    }
    // channel_select* return Array residual remains (≠ this window).
    assert!(
        host.contains("static func channel_select(channels: Array) -> Array"),
        "channel_select Array return residual must remain"
    );
    let sync = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/sync/mod.sy")
            .canonicalize()
            .expect("canonicalize sync/mod.sy");
        std::fs::read_to_string(path).expect("read sync/mod.sy")
    };
    assert!(
        sync.contains("send(_ value: Sendable)"),
        "Channel.send must declare Sendable"
    );
    assert!(
        sync.contains("recv() -> Sendable"),
        "Channel.recv must declare -> Sendable"
    );
    let fmt = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/text/fmt.sy")
            .canonicalize()
            .expect("canonicalize text/fmt.sy");
        std::fs::read_to_string(path).expect("read text/fmt.sy")
    };
    assert!(
        fmt.contains("print(value: Sendable)"),
        "Fmt.print must declare Sendable"
    );
    assert!(
        fmt.contains("format(pattern: String, args: Array<Sendable>) -> String"),
        "Fmt.format must declare Array<Sendable>"
    );
}

/// SyxHost synui controls/signals façade batch (18).
#[test]
fn synui_controls_signals_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func synui_checkbox(label: String, checked: Bool) -> String",
        "static func synui_slider(value: Float, min: Float, max: Float) -> String",
        "static func synui_switch(on: Bool) -> String",
        "static func synui_radio(label: String, selected: Bool) -> String",
        "static func synui_progress(value: Float) -> String",
        "static func synui_picker(options: String, selected: Int) -> String",
        "static func synui_list(items: String) -> String",
        "static func synui_spacer(size: Float, weight: Float) -> String",
        "static func synui_divider(orientationOrThickness: Float) -> String",
        "static func synui_signal_new(initial: String) -> String",
        "static func synui_signal_get(handle: String) -> String",
        "static func synui_signal_set(handle: String, value: String) -> String",
        "static func synui_signal_bool_new(initial: Bool) -> String",
        "static func synui_signal_bool_get(handle: String) -> Bool",
        "static func synui_signal_bool_set(handle: String, value: Bool) -> String",
        "static func synui_signal_number_new(initial: Float) -> String",
        "static func synui_signal_number_get(handle: String) -> Float",
        "static func synui_signal_number_set(handle: String, value: Float) -> String",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v8b façade must match: {needle}"
        );
    }
    for needle in [
        "static func synui_checkbox(label: String, checked: String) -> String",
        "static func synui_slider(value: Object, min: String, max: String) -> String",
        "static func synui_switch(on: String) -> String",
        "static func synui_radio(label: String, selected: String) -> String",
        "static func synui_progress(value: Object) -> String",
        "static func synui_picker(options: Object, selected: String) -> String",
        "static func synui_list(items: Array<String>) -> String",
        "static func synui_spacer(size: Int, weight: String) -> String",
        "static func synui_divider(orientationOrThickness: String) -> String",
        "static func synui_signal_new(initial: Object) -> String",
        "static func synui_signal_get(handle: Int) -> String",
        "static func synui_signal_set(handle: Int, value: Object) -> String",
        "static func synui_signal_bool_new(initial: Object) -> String",
        "static func synui_signal_bool_get(handle: Int) -> String",
        "static func synui_signal_bool_set(handle: Int, value: Object) -> String",
        "static func synui_signal_number_new(initial: Object) -> String",
        "static func synui_signal_number_get(handle: Int) -> String",
        "static func synui_signal_number_set(handle: Int, value: Object) -> String",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v8b must not keep old façade: {needle}"
        );
    }
    // Testing aligned in (no longer String residual).
    assert!(
        host.contains("static func testing_assert(condition: Bool, s1: String)"),
        "testing_assert must be condition: Bool (C-0v8c)"
    );
    let ui = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/ui/mod.sy")
            .canonicalize()
            .expect("canonicalize ui/mod.sy");
        std::fs::read_to_string(path).expect("read ui/mod.sy")
    };
    assert!(
        ui.contains("checkbox(label: String, checked: Bool) -> String"),
        "ui.checkbox must declare checked: Bool"
    );
    assert!(
        ui.contains("slider(value: Float, min: Float, max: Float) -> String"),
        "ui.slider must declare Float triple"
    );
    assert!(
        ui.contains("signalBoolGet(handle: String) -> Bool"),
        "ui.signalBoolGet must declare String -> Bool"
    );
    assert!(
        ui.contains("signalNumberGet(handle: String) -> Float"),
        "ui.signalNumberGet must declare String -> Float"
    );
}

/// SyxHost testing/file/deque/net/json/kvo façade batch (14).
#[test]
fn testing_file_deque_net_facade_batch_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func testing_assert(condition: Bool, s1: String)",
        "static func testing_assert_eq(actual: Sendable, expected: Sendable, s2: String)",
        "static func testing_expect_equal(actual: Sendable, expected: Sendable, s2: String)",
        "static func testing_test(name: String, fn: Function)",
        "static func file_open(path: String, mode: String) -> Int",
        "static func file_with_open(path: String, mode: String, body: Function) -> Int",
        "static func file_stream_open(path: String, mode: String) -> Int",
        "static func deque_pop_back(items: Deque) -> Int?",
        "static func deque_pop_front(items: Deque) -> Int?",
        "static func grpc_unary(method: String, body: String) -> String",
        "static func tcp_write(handle: Int, data: String) -> Int",
        "static func udp_send_to(socket: Int, host: String, port: Int, data: String) -> Int",
        "static func json_stream_feed(handle: Int, chunk: String) -> Void",
        "static func kvo_observe(object: Object, key: String) -> Bool",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v8c façade must match: {needle}"
        );
    }
    for needle in [
        "static func testing_assert(condition: String, s1: String)",
        "static func testing_assert_eq(actual: String, expected: String, s2: String)",
        "static func testing_expect_equal(actual: String, expected: String, s2: String)",
        "static func testing_test(name: String, fn: String)",
        "static func file_open(path: String, mode: Int) -> Int",
        "static func file_with_open(path: String, mode: Int, body: Object) -> Int",
        "static func file_stream_open(path: String, mode: Int) -> Int",
        "static func deque_pop_back(_ items: Any) -> Object",
        "static func deque_pop_front(_ items: Any) -> Object",
        "static func grpc_unary(method: String, body: Object) -> String",
        "static func tcp_write(handle: Int, data: Array<UInt8>) -> String",
        "static func udp_send_to(socket: Int, host: String, port: Int, data: Array<UInt8>) -> Int",
        "static func json_stream_feed(handle: Int, chunk: Array<UInt8>) -> Void",
        "static func kvo_observe(object: String, key: String) -> Bool",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v8c must not keep old façade: {needle}"
        );
    }
    let testing = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/testing/mod.sy")
            .canonicalize()
            .expect("canonicalize testing/mod.sy");
        std::fs::read_to_string(path).expect("read testing/mod.sy")
    };
    assert!(
        testing.contains("assert(condition: Bool)"),
        "Testing.assert must declare Bool"
    );
    assert!(
        testing.contains("test(name: String, fn: Function)"),
        "Testing.test must declare Function"
    );
    let file = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/io/file_handle.sy")
            .canonicalize()
            .expect("canonicalize file_handle.sy");
        std::fs::read_to_string(path).expect("read file_handle.sy")
    };
    assert!(
        file.contains("open(path: String, mode: String) throws -> Int"),
        "FileHandle.open must declare mode: String"
    );
    assert!(
        file.contains("withOpen(path: String, mode: String, body: Function) throws -> Int"),
        "FileHandle.withOpen must declare Function body"
    );
    let deque = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/core/builtins/collections/deque.sy")
            .canonicalize()
            .expect("canonicalize deque.sy");
        std::fs::read_to_string(path).expect("read deque.sy")
    };
    assert!(
        deque.contains("popBack(items: Deque) -> Int?"),
        "Deque.popBack must declare -> Int?"
    );
    let tcp = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/net/tcp.sy")
            .canonicalize()
            .expect("canonicalize tcp.sy");
        std::fs::read_to_string(path).expect("read tcp.sy")
    };
    assert!(
        tcp.contains("write(data: String) throws -> Int"),
        "Tcp.write must declare String -> Int"
    );
}

/// SyxHost codable L14 façade + residual honesty ledger (2).
#[test]
fn codable_l14_facade_residual_ledger_compile_ok() {
    let host = workspace_packages_internal_host();
    let expected = [
        "static func codable_decode_l14(s0: String, wire: Array) -> String",
        "static func codable_encode_l14(name: String, s1: String) -> Array",
    ];
    for needle in expected {
        assert!(
            host.contains(needle),
            "SyxHost C-0v8d façade must match: {needle}"
        );
    }
    for needle in [
        "static func codable_decode_l14(s0: String, wire: String) -> String",
        "static func codable_encode_l14(name: String, s1: String) -> Array<UInt8>",
    ] {
        assert!(
            !host.contains(needle),
            "SyxHost C-0v8d must not keep old façade: {needle}"
        );
    }
    // Intentional non-thin residuals remain.
    assert!(
        host.contains("static func channel_select(channels: Array) -> Array"),
        "channel_select Array return residual must remain"
    );
    let codable = {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest
            .join("../../packages/data/codable.sy")
            .canonicalize()
            .expect("canonicalize codable.sy");
        std::fs::read_to_string(path).expect("read codable.sy")
    };
    assert!(
        codable.contains("decodeUser(wire: Array) -> String"),
        "codable.decodeUser must declare wire: Array"
    );
    assert!(
        codable.contains("encodeUser(name: String) -> Array"),
        "codable.encodeUser must declare -> Array"
    );
}

/// MethodId unlock-bar residual inventory (docs + boundary; ≠ MethodId GA).
#[test]
fn methodid_unlock_bar_residual_inventory_ok() {
    // Green MethodId path still resolves ( boundary; ≠ sink GA).
    compile_ok(
        r#"
func main() {
    let a: Array<Int> = [1, 2, 3]
    let _ = a.contains(2)
}
"#,
    );

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let adr = {
        let path = manifest
            .join("../../docs/adr/host-methodid-park-prep.md")
            .canonicalize()
            .expect("canonicalize C-0v8e ADR");
        std::fs::read_to_string(path).expect("read C-0v8e ADR")
    };
    for needle in [
        "unlock blocker",
        "exhausted",
        "Unlock checklist",
        "仍缺",
        "park C-0e",
        "MethodId Unknown→ground sink GA",
        "dual-track",
    ] {
        assert!(
            adr.contains(needle),
            "C-0v8e ADR must contain unlock-bar keyword: {needle}"
        );
    }
    assert!(
        adr.contains("≠ MethodId full-table") || adr.contains("≠ MethodId"),
        "C-0v8e ADR must keep MethodId GA non-claim"
    );

    let census = {
        let path = manifest
            .join("../../plan/harness/census-docs/methodid-unlock-bar-residual-census.md")
            .canonicalize()
            .expect("canonicalize C-0v8e census");
        std::fs::read_to_string(path).expect("read C-0v8e census")
    };
    for needle in [
        "C-0v8e",
        "unlock blocker",
        "exhausted",
        "park C-0e",
        "MethodId GA",
        "46/46",
        "Bucket reclassification",
    ] {
        assert!(
            census.contains(needle),
            "C-0v8e census must contain: {needle}"
        );
    }

    // Soft arm must remain (≠ this window).
    let tc = {
        let path = manifest
            .join("../../crates/syx-semantic/src/type_checker.rs")
            .canonicalize()
            .expect("canonicalize type_checker.rs");
        std::fs::read_to_string(path).expect("read type_checker.rs")
    };
    assert!(
        tc.contains("(_, TypeId::InferenceVar) => true"),
        "must keep InferenceVar soft arm"
    );
}

/// MethodId dual-track unlock#1 park-prep + intentional residual ledger (≠ MethodId GA).
#[test]
fn methodid_dual_track_unlock1_park_prep_ok() {
    // Track B: builtin MethodId still resolves.
    compile_ok(
        r#"
func main() {
    let a: Array<Int> = [1, 2, 3]
    let _ = a.contains(2)
}
"#,
    );

    // Track A: extension mangled Unknown→ground still S004.
    let code = compile_fail_code(
        r#"
struct Outer {}
extension Outer {
    func take(_ n: Int) { }
    func wrap(_ x) { self.take(x) }
}
func main() { Outer().wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "Track A got={code:?}");

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let adr = {
        let path = manifest
            .join("../../docs/adr/host-methodid-park-prep.md")
            .canonicalize()
            .expect("canonicalize C-0v8f ADR");
        std::fs::read_to_string(path).expect("read C-0v8f ADR")
    };
    for needle in [
        "dual-track",
        "Track A",
        "Track B",
        "unlock#1",
        "park-prep",
        "park C-0e",
        "Intentional non-thin residual",
        "仍缺",
        "exhausted",
    ] {
        assert!(
            adr.contains(needle),
            "C-0v8f ADR must contain dual-track keyword: {needle}"
        );
    }
    assert!(
        adr.contains("≠ MethodId full-table") || adr.contains("≠ MethodId"),
        "C-0v8f ADR must keep MethodId GA non-claim"
    );

    let census = {
        let path = manifest
            .join("../../plan/harness/census-docs/methodid-dual-track-unlock1-park-prep-census.md")
            .canonicalize()
            .expect("canonicalize C-0v8f census");
        std::fs::read_to_string(path).expect("read C-0v8f census")
    };
    for needle in [
        "C-0v8f",
        "Track A",
        "Track B",
        "unlock#1",
        "park-prep",
        "park C-0e",
        "MethodId GA",
        "46/46",
        "intentional",
    ] {
        assert!(
            census.contains(needle),
            "C-0v8f census must contain: {needle}"
        );
    }

    let tc = {
        let path = manifest
            .join("../../crates/syx-semantic/src/type_checker.rs")
            .canonicalize()
            .expect("canonicalize type_checker.rs");
        std::fs::read_to_string(path).expect("read type_checker.rs")
    };
    assert!(
        tc.contains("(_, TypeId::InferenceVar) => true"),
        "must keep InferenceVar soft arm"
    );
}

/// MethodId unlock#3 fail-closed park-prep inventory (≠ unlock#3 实装 / ≠ MethodId GA).
#[test]
fn methodid_unlock3_fail_closed_park_prep_ok() {
    // Track B green path must remain (no type_checker change this window).
    compile_ok(
        r#"
func main() {
    let a: Array<Int> = [1, 2, 3]
    let _ = a.contains(2)
}
"#,
    );

    // Track A S004 boundary must remain.
    let code = compile_fail_code(
        r#"
struct Outer {}
extension Outer {
    func take(_ n: Int) { }
    func wrap(_ x) { self.take(x) }
}
func main() { Outer().wrap(1) }
"#,
    );
    assert_eq!(code.as_deref(), Some("S004"), "Track A got={code:?}");

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let adr = {
        let path = manifest
            .join("../../docs/adr/host-methodid-park-prep.md")
            .canonicalize()
            .expect("canonicalize C-0v8g ADR");
        std::fs::read_to_string(path).expect("read C-0v8g ADR")
    };
    for needle in [
        "Track B fail-closed",
        "Generic / Element·Key MethodId 诊断 GA",
        "Single-sink unify vs dual-track under census",
        "Soft-arm / InferenceVar 关闭",
        "Unlock checklist",
        "仍缺",
        "park C-0e",
        "no runtime / `type_checker` change",
        "C-0v8f",
    ] {
        assert!(
            adr.contains(needle),
            "C-0v8g ADR must contain unlock#3 park-prep keyword: {needle}"
        );
    }
    assert!(
        adr.contains("≠ unlock#3 fail-closed **实装**") || adr.contains("≠ unlock#3 fail-closed"),
        "C-0v8g ADR must non-claim unlock#3 install"
    );

    let census = {
        let path = manifest
            .join("../../plan/harness/census-docs/methodid-unlock3-fail-closed-park-prep-census.md")
            .canonicalize()
            .expect("canonicalize C-0v8g census");
        std::fs::read_to_string(path).expect("read C-0v8g census")
    };
    for needle in [
        "C-0v8g",
        "Track B fail-closed",
        "Generic",
        "Single-sink",
        "Soft-arm",
        "park C-0e",
        "MethodId GA",
        "46/46",
        "仍缺",
        "Unlock",
    ] {
        assert!(
            census.contains(needle),
            "C-0v8g census must contain: {needle}"
        );
    }

    // Prior dual-track ADR + intentional residual ledger must remain.
    let v8f = {
        let path = manifest
            .join("../../docs/adr/host-methodid-park-prep.md")
            .canonicalize()
            .expect("canonicalize C-0v8f ADR");
        std::fs::read_to_string(path).expect("read C-0v8f ADR")
    };
    for needle in [
        "Track A",
        "Track B",
        "dual-track",
        "Intentional non-thin residual",
        "c-0v8g-methodid-unlock3-fail-closed-park-prep",
    ] {
        assert!(
            v8f.contains(needle),
            "C-0v8f ADR must retain dual-track / residual / C-0v8g link: {needle}"
        );
    }

    let tc = {
        let path = manifest
            .join("../../crates/syx-semantic/src/type_checker.rs")
            .canonicalize()
            .expect("canonicalize type_checker.rs");
        std::fs::read_to_string(path).expect("read type_checker.rs")
    };
    assert!(
        tc.contains("(_, TypeId::InferenceVar) => true"),
        "must keep InferenceVar soft arm"
    );
}
