//! Remaining same-sign integer narrowing OOR sites: collections, Optional wrap,
//! enum payload, tuple element, typed closure args, and KeyPath stores. Chapter 3 / 20.

use syx_driver::{compile_and_run_embedded, DriverOptions};

fn opts() -> DriverOptions {
    DriverOptions::default()
}

fn run_ok(src: &str) -> Vec<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &opts())
        .unwrap_or_else(|e| {
            panic!(
                "expected Ok, got {}:{}",
                e.code.as_deref().unwrap_or("?"),
                e.message
            )
        })
        .printed
}

fn run_err(src: &str) -> syx_diagnostics::SyxDiagnostic {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &opts()).expect_err("narrow OOR")
}

fn assert_r003(src: &str) {
    let err = run_err(src);
    assert_eq!(err.code.as_deref(), Some("R003"));
    assert!(
        err.message.contains("out of range"),
        "message={}",
        err.message
    );
}

#[test]
fn remaining_narrow_array_literal_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    let xs: Array<Int8> = [a]
    print(xs)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_omitted_main_array_literal_oor_is_r003() {
    assert_r003(
        r#"
let a: Int = 128
let xs: Array<Int8> = [a]
print(xs)
print("after")
"#,
    );
}

#[test]
fn remaining_narrow_array_append_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    var xs: Array<Int8> = []
    xs.append(a)
    print(xs)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_array_index_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    var xs: Array<Int8> = [0]
    xs[0] = a
    print(xs)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_field_array_index_oor_is_r003() {
    assert_r003(
        r#"
class S {
    var xs: Array<Int8>
    init() { self.xs = [0] }
}
func main() {
    let a: Int = 128
    var s = S()
    s.xs[0] = a
    print(s.xs)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_dict_write_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    var d: Dictionary<String, Int8> = [:]
    d["k"] = a
    print(d["k"]!)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_set_insert_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    var s: Set<Int8> = []
    print(s.insert(a))
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_optional_wrap_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    let x: Int8? = a
    print(x!)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_optional_return_oor_is_r003() {
    assert_r003(
        r#"
func wrap(_ a: Int) -> Int8? { return a }
func main() {
    print(wrap(128)!)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_enum_payload_oor_is_r003() {
    assert_r003(
        r#"
enum E { case n(Int8) }
func main() {
    let a: Int = 128
    let e = E.n(a)
    print(e)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_tuple_elem_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    var t: (Int8, Int) = (0, 1)
    t.0 = a
    print(t.0)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_typed_closure_arg_oor_is_r003() {
    assert_r003(
        r#"
func main() {
    let a: Int = 128
    let f: (Int8) -> Int8 = { x in x }
    print(f(a))
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_keypath_store_oor_is_r003() {
    assert_r003(
        r#"
class Box {
    var n: Int8
    init() { self.n = 0 }
}
func main() {
    let a: Int = 128
    var b = Box()
    b[keyPath: \Box.n] = a
    print(b.n)
    print("after")
}
"#,
    );
}

#[test]
fn remaining_narrow_array_literal_inrange_prints() {
    let printed = run_ok(
        r#"
func main() {
    let xs: Array<Int8> = [8]
    print(xs)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "[8]"),
        "printed={printed:?}"
    );
}

#[test]
fn remaining_narrow_keypath_store_inrange_prints() {
    let printed = run_ok(
        r#"
class Box {
    var n: Int8
    init() { self.n = 0 }
}
func main() {
    let a: Int = 8
    var b = Box()
    b[keyPath: \Box.n] = a
    print(b.n)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "8"),
        "printed={printed:?}"
    );
}
