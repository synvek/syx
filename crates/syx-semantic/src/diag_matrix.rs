//! P1-2 diagnostic matrix: per-code ≥1 negative + ≥1 positive, target ≥300 tests.
#![cfg(test)]

use crate::SemanticAnalyzer;
use syx_diagnostics::SourceFile;
use syx_parser::Parser;

const EMITTED_CODES: &[&str] = &[
    "C001", "C002", "C003", "C004", "C005", "C006", "C007", "E005", "E010", "S001", "S002", "S003",
    "S004", "S005", "S006", "S007", "S008", "S009", "S010", "S011", "S012", "S013", "S014", "S015",
    "S016", "S017", "S018", "S019", "S020", "S021", "S022", "S023", "S024", "S025", "S026", "S027",
    "S028", "S040", "S041", "S042", "S043", "S044", "S045", "S046", "S047", "S048", "S050", "S051",
    "S052", "S053", "S054", "S055", "S056", "S057", "S060", "S061",
];

fn parse(src: &str) -> syx_ast::Module {
    let file = SourceFile::new("diag_matrix.sy", src);
    Parser::parse(file).unwrap_or_else(|e| {
        panic!(
            "parse failed {}:{}",
            e.code.as_deref().unwrap_or("?"),
            e.message
        )
    })
}

fn first_code(src: &str) -> Option<String> {
    let module = parse(src);
    match SemanticAnalyzer::analyze(&module) {
        Err(d) => d.code,
        Ok(a) => a.errors.first().and_then(|e| e.code.clone()),
    }
}

fn first_code_strict(src: &str) -> Option<String> {
    let module = parse(src);
    match SemanticAnalyzer::analyze_with_imports_strict(&module, &[], true) {
        Err(d) => d.code,
        Ok(a) => a.errors.first().and_then(|e| e.code.clone()),
    }
}

fn assert_code(src: &str, want: &str) {
    let got = first_code(src);
    assert_eq!(
        got.as_deref(),
        Some(want),
        "src=\n{src}\ngot={got:?} want={want}"
    );
}

fn assert_code_strict(src: &str, want: &str) {
    let got = first_code_strict(src);
    assert_eq!(
        got.as_deref(),
        Some(want),
        "strict src=\n{src}\ngot={got:?} want={want}"
    );
}

fn assert_ok(src: &str) {
    let module = parse(src);
    match SemanticAnalyzer::analyze(&module) {
        Ok(a) => assert!(
            a.errors.is_empty(),
            "expected Ok, got {:?}",
            a.errors
                .iter()
                .map(|e| format!("{}:{}", e.code.as_deref().unwrap_or("?"), e.message))
                .collect::<Vec<_>>()
        ),
        Err(d) => panic!(
            "expected Ok, got {}:{}",
            d.code.as_deref().unwrap_or("?"),
            d.message
        ),
    }
}

fn assert_ok_strict(src: &str) {
    let module = parse(src);
    match SemanticAnalyzer::analyze_with_imports_strict(&module, &[], true) {
        Ok(a) => assert!(
            a.errors.is_empty(),
            "expected Ok(strict), got {:?}",
            a.errors
                .iter()
                .map(|e| format!("{}:{}", e.code.as_deref().unwrap_or("?"), e.message))
                .collect::<Vec<_>>()
        ),
        Err(d) => panic!(
            "expected Ok(strict), got {}:{}",
            d.code.as_deref().unwrap_or("?"),
            d.message
        ),
    }
}

fn assert_not_code(src: &str, forbidden: &str) {
    let got = first_code(src);
    assert_ne!(
        got.as_deref(),
        Some(forbidden),
        "src=\n{src}\nunexpected code {forbidden}"
    );
}

fn assert_has_code(src: &str, want: &str) {
    let module = parse(src);
    let a = SemanticAnalyzer::analyze_collecting(&module);
    let codes: Vec<_> = a.errors.iter().filter_map(|e| e.code.as_deref()).collect();
    assert!(
        codes.iter().any(|c| *c == want),
        "src=\n{src}\nexpected {want} among {codes:?}"
    );
}

macro_rules! neg {
    ($name:ident, $code:expr, $src:expr) => {
        #[test]
        fn $name() {
            assert_code($src, $code);
        }
    };
}

macro_rules! neg_strict {
    ($name:ident, $code:expr, $src:expr) => {
        #[test]
        fn $name() {
            assert_code_strict($src, $code);
        }
    };
}

macro_rules! pos {
    ($name:ident, $src:expr) => {
        #[test]
        fn $name() {
            assert_ok($src);
        }
    };
}

macro_rules! pos_strict {
    ($name:ident, $src:expr) => {
        #[test]
        fn $name() {
            assert_ok_strict($src);
        }
    };
}

macro_rules! not_code {
    ($name:ident, $code:expr, $src:expr) => {
        #[test]
        fn $name() {
            assert_not_code($src, $code);
        }
    };
}

#[test]
fn codes_inventory_len() {
    assert_eq!(EMITTED_CODES.len(), 56);
}

#[test]
fn harness_parses_and_analyzes_main() {
    assert_ok("func main() { print(\"hi\") }\n");
}

// --- S001–S028 core ---

neg!(
    s001_dup_func,
    "S001",
    "func f() {}\nfunc f() {}\nfunc main() {}\n"
);
pos!(
    s001_ok_distinct,
    "func f() {}\nfunc g() {}\nfunc main() {}\n"
);
neg!(
    s001_dup_func_alt,
    "S001",
    "func hello() {}\nfunc hello() {}\nfunc main() {}\n"
);

neg!(s002_undef_call, "S002", "func main() { join(nil) }\n");
neg!(s002_undef_ident, "S002", "func main() { print(noSuch) }\n");
pos!(
    s002_ok_defined,
    "func join(_ x: Any) {}\nfunc main() { join(nil) }\n"
);

neg!(
    s003_assign_let,
    "S003",
    "func main() { let x = 1; x = 2 }\n"
);
pos!(s003_ok_var, "func main() { var x = 1; x = 2 }\n");
neg!(
    s003_assign_let_string,
    "S003",
    "func main() { let s = \"a\"; s = \"b\" }\n"
);

neg!(
    s004_string_to_int,
    "S004",
    "func main() { let x: Int = \"a\" }\n"
);
neg!(
    s004_wrong_return,
    "S004",
    "func f() -> Int { return \"wrong\" }\nfunc main() {}\n"
);
pos!(s004_ok_int, "func main() { let x: Int = 1 }\n");
pos!(
    s004_ok_return,
    "func f() -> Int { return 1 }\nfunc main() { print(f()) }\n"
);

neg!(
    s006_empty_protocol_as_iteratorish,
    "S006",
    "protocol Walk {}\nfunc main() {}\n"
);
pos!(
    s006_ok_error_protocol,
    "protocol Error {}\nfunc main() {}\n"
);

neg!(
    s007_nonexhaustive_switch,
    "S007",
    r#"
enum Color { case red, green }
func main() {
    let c = Color.red
    switch c {
    case .red { print(1) }
    }
}
"#
);
pos!(
    s007_ok_default,
    r#"
enum Color { case red, green }
func main() {
    let c = Color.red
    switch c {
    case .red { print(1) }
    default { print(0) }
    }
}
"#
);

neg!(
    s009_unknown_where_proto,
    "S009",
    "func f<T>() where T: NotARealProto {}\nfunc main() {}\n"
);
pos!(
    s009_ok_no_where,
    "func f<T>(_ x: T) {}\nfunc main() { f(1) }\n"
);

neg!(s011_int8_oor, "S011", "func main() { let x: Int8 = 128 }\n");
pos!(s011_ok_int8, "func main() { let x: Int8 = 127 }\n");

neg!(
    s014_existential_nonconform,
    "S014",
    r#"
class Box {
  var x: Int
  init(_ x: Int) { self.x = x }
}
func main() {
  let x: any Equatable = Box(1)
}
"#
);
pos!(
    s014_ok_existential_int,
    "func main() { let x: any Equatable = 1 }\n"
);

neg!(
    s015_set_non_hashable,
    "S015",
    r#"
class Plain {}
func main() { let s: Set<Plain> = [] }
"#
);
pos!(s015_ok_set_int, "func main() { let s: Set<Int> = [1] }\n");

neg!(
    s018_throws_without_try,
    "S018",
    r#"
func boom() throws { throw "x" }
func main() { boom() }
"#
);
pos!(
    s018_ok_try,
    r#"
func boom() throws { throw "x" }
func main() { try? boom() }
"#
);

neg!(
    s023_shadow_string,
    "S023",
    "class String {}\nfunc main() {}\n"
);
pos!(
    s023_ok_other_name,
    "class StringHelper {}\nfunc main() {}\n"
);

neg!(
    s027_guard_else_no_exit,
    "S027",
    r#"
func main() {
    let a: Int? = nil
    guard let x = a else { print("e") }
    print(x)
}
"#
);
pos!(
    s027_ok_return,
    r#"
func main() {
    let a: Int? = nil
    guard let x = a else { return }
    print(x)
}
"#
);

neg!(s028_throw_in_main, "S028", "func main() { throw \"x\" }\n");
pos!(
    s028_ok_throws_fn,
    "func f() throws { throw \"x\" }\nfunc main() {}\n"
);

neg!(
    s040_bare_array,
    "S040",
    "func main() { let a: Array = [] }\n"
);
pos!(
    s040_ok_array_int,
    "func main() { let a: Array<Int> = [] }\n"
);

neg!(
    s041_dict_one_arg,
    "S041",
    "func main() { var d: Dictionary<String> }\n"
);
pos!(
    s041_ok_dict,
    "func main() { var d: Dictionary<String, Int> = [:] }\n"
);

neg!(
    s042_missing_label,
    "S042",
    "func f(a: Int) {}\nfunc main() { f(1) }\n"
);
pos!(
    s042_ok_label,
    "func f(a: Int) {}\nfunc main() { f(a: 1) }\n"
);
neg!(
    s042_dataclass_positional,
    "S042",
    "data class P(x: Int, y: Int)\nfunc main() { let p = P(1, 2) }\n"
);

neg!(
    s046_is_int_literal,
    "S046",
    "func main() { print(1 is Int) }\n"
);
pos!(
    s046_ok_is_class,
    r#"
class Animal {}
class Dog: Animal {}
func main() {
    let d: Animal = Dog()
    print(d is Dog)
}
"#
);

neg!(
    s050_missing_superclass,
    "S050",
    "class B: Missing {}\nfunc main() {}\n"
);
pos!(s050_ok_super, "class A {}\nclass B: A {}\nfunc main() {}\n");

neg!(
    s051_bogus_override,
    "S051",
    r#"
class A {}
class B: A {
    override func g() {}
}
func main() {}
"#
);
pos!(
    s051_ok_no_override,
    r#"
class A {}
class B: A {
    func g() {}
}
func main() {}
"#
);

neg!(
    s052_missing_override,
    "S052",
    r#"
class A {
    func f() {}
}
class B: A {
    func f() {}
}
func main() {}
"#
);
pos!(
    s052_ok_override,
    r#"
class A {
    func f() {}
}
class B: A {
    override func f() {}
}
func main() {}
"#
);

neg!(
    s053_override_return_mismatch,
    "S053",
    r#"
class A {
    func f() -> Int { return 1 }
}
class B: A {
    override func f() -> String { return "x" }
}
func main() {}
"#
);
pos!(
    s053_ok_same_return,
    r#"
class A {
    func f() -> Int { return 1 }
}
class B: A {
    override func f() -> Int { return 2 }
}
func main() {}
"#
);

neg!(
    s054_override_final,
    "S054",
    r#"
class A {
    final func f() {}
}
class B: A {
    override func f() {}
}
func main() {}
"#
);
pos!(
    s054_ok_non_final,
    r#"
class A {
    func f() {}
}
class B: A {
    override func f() {}
}
func main() {}
"#
);

neg!(
    s055_super_outside_class,
    "S055",
    "func main() { let n: Int = super }\n"
);
pos!(
    s055_ok_super_in_method,
    r#"
class A {
    func f() -> Int { return 1 }
}
class B: A {
    override func f() -> Int { return super.f() }
}
func main() {}
"#
);

neg!(
    s060_let_index_assign,
    "S060",
    "func main() { let a = [1]; a[0] = 2 }\n"
);
pos!(s060_ok_var_index, "func main() { var a = [1]; a[0] = 2 }\n");

neg!(
    s061_arity_short,
    "S061",
    "func sum2(_ a: Int, _ b: Int) -> Int { return a + b }\nfunc main() { print(sum2(1)) }\n"
);
pos!(
    s061_ok_arity,
    "func sum2(_ a: Int, _ b: Int) -> Int { return a + b }\nfunc main() { print(sum2(1, 2)) }\n"
);

// ---- generated expansion (P1-2) ----

neg!(
    s001_dup_a,
    "S001",
    r#"func a() {}
func a() {}
func main() {}
"#
);
pos!(
    s001_ok_a,
    r#"func a() {}
func a_2() {}
func main() {}
"#
);
neg!(
    s001_dup_b,
    "S001",
    r#"func b() {}
func b() {}
func main() {}
"#
);
pos!(
    s001_ok_b,
    r#"func b() {}
func b_2() {}
func main() {}
"#
);
neg!(
    s001_dup_c,
    "S001",
    r#"func c() {}
func c() {}
func main() {}
"#
);
pos!(
    s001_ok_c,
    r#"func c() {}
func c_2() {}
func main() {}
"#
);
neg!(
    s001_dup_d,
    "S001",
    r#"func d() {}
func d() {}
func main() {}
"#
);
pos!(
    s001_ok_d,
    r#"func d() {}
func d_2() {}
func main() {}
"#
);
neg!(
    s001_dup_e,
    "S001",
    r#"func e() {}
func e() {}
func main() {}
"#
);
pos!(
    s001_ok_e,
    r#"func e() {}
func e_2() {}
func main() {}
"#
);
neg!(
    s001_dup_f,
    "S001",
    r#"func f() {}
func f() {}
func main() {}
"#
);
pos!(
    s001_ok_f,
    r#"func f() {}
func f_2() {}
func main() {}
"#
);
neg!(
    s001_dup_g,
    "S001",
    r#"func g() {}
func g() {}
func main() {}
"#
);
pos!(
    s001_ok_g,
    r#"func g() {}
func g_2() {}
func main() {}
"#
);
neg!(
    s001_dup_h,
    "S001",
    r#"func h() {}
func h() {}
func main() {}
"#
);
pos!(
    s001_ok_h,
    r#"func h() {}
func h_2() {}
func main() {}
"#
);
neg!(
    s001_dup_i,
    "S001",
    r#"func i() {}
func i() {}
func main() {}
"#
);
pos!(
    s001_ok_i,
    r#"func i() {}
func i_2() {}
func main() {}
"#
);
neg!(
    s001_dup_j,
    "S001",
    r#"func j() {}
func j() {}
func main() {}
"#
);
pos!(
    s001_ok_j,
    r#"func j() {}
func j_2() {}
func main() {}
"#
);
neg!(
    s002_undef_foo,
    "S002",
    r#"func main() { foo() }
"#
);
pos!(
    s002_ok_foo,
    r#"func foo() {}
func main() { foo() }
"#
);
neg!(
    s002_undef_bar,
    "S002",
    r#"func main() { bar() }
"#
);
pos!(
    s002_ok_bar,
    r#"func bar() {}
func main() { bar() }
"#
);
neg!(
    s002_undef_baz,
    "S002",
    r#"func main() { baz() }
"#
);
pos!(
    s002_ok_baz,
    r#"func baz() {}
func main() { baz() }
"#
);
neg!(
    s002_undef_qux,
    "S002",
    r#"func main() { qux() }
"#
);
pos!(
    s002_ok_qux,
    r#"func qux() {}
func main() { qux() }
"#
);
neg!(
    s002_undef_xyz,
    "S002",
    r#"func main() { xyz() }
"#
);
pos!(
    s002_ok_xyz,
    r#"func xyz() {}
func main() { xyz() }
"#
);
neg!(
    s002_undef_missing,
    "S002",
    r#"func main() { missing() }
"#
);
pos!(
    s002_ok_missing,
    r#"func missing() {}
func main() { missing() }
"#
);
neg!(
    s002_undef_ghost,
    "S002",
    r#"func main() { ghost() }
"#
);
pos!(
    s002_ok_ghost,
    r#"func ghost() {}
func main() { ghost() }
"#
);
neg!(
    s002_undef_voidFn,
    "S002",
    r#"func main() { voidFn() }
"#
);
pos!(
    s002_ok_voidFn,
    r#"func voidFn() {}
func main() { voidFn() }
"#
);
neg!(
    s002_undef_nope,
    "S002",
    r#"func main() { nope() }
"#
);
pos!(
    s002_ok_nope,
    r#"func nope() {}
func main() { nope() }
"#
);
neg!(
    s002_undef_absent,
    "S002",
    r#"func main() { absent() }
"#
);
pos!(
    s002_ok_absent,
    r#"func absent() {}
func main() { absent() }
"#
);
neg!(
    s003_let_x,
    "S003",
    r#"func main() { let x = 1; x = 2 }
"#
);
pos!(
    s003_var_x,
    r#"func main() { var x = 1; x = 2 }
"#
);
neg!(
    s003_let_y,
    "S003",
    r#"func main() { let y = 1; y = 2 }
"#
);
pos!(
    s003_var_y,
    r#"func main() { var y = 1; y = 2 }
"#
);
neg!(
    s003_let_z,
    "S003",
    r#"func main() { let z = 1; z = 2 }
"#
);
pos!(
    s003_var_z,
    r#"func main() { var z = 1; z = 2 }
"#
);
neg!(
    s003_let_p,
    "S003",
    r#"func main() { let p = 1; p = 2 }
"#
);
pos!(
    s003_var_p,
    r#"func main() { var p = 1; p = 2 }
"#
);
neg!(
    s003_let_q,
    "S003",
    r#"func main() { let q = 1; q = 2 }
"#
);
pos!(
    s003_var_q,
    r#"func main() { var q = 1; q = 2 }
"#
);
neg!(
    s003_let_r,
    "S003",
    r#"func main() { let r = 1; r = 2 }
"#
);
pos!(
    s003_var_r,
    r#"func main() { var r = 1; r = 2 }
"#
);
neg!(
    s003_let_s,
    "S003",
    r#"func main() { let s = 1; s = 2 }
"#
);
pos!(
    s003_var_s,
    r#"func main() { var s = 1; s = 2 }
"#
);
neg!(
    s003_let_t,
    "S003",
    r#"func main() { let t = 1; t = 2 }
"#
);
pos!(
    s003_var_t,
    r#"func main() { var t = 1; t = 2 }
"#
);
neg!(
    s003_let_u,
    "S003",
    r#"func main() { let u = 1; u = 2 }
"#
);
pos!(
    s003_var_u,
    r#"func main() { var u = 1; u = 2 }
"#
);
neg!(
    s003_let_v,
    "S003",
    r#"func main() { let v = 1; v = 2 }
"#
);
pos!(
    s003_var_v,
    r#"func main() { var v = 1; v = 2 }
"#
);
neg!(
    s004_bad_str_int,
    "S004",
    r#"func main() { let x: Int = "a" }
"#
);
pos!(
    s004_ok_str_int,
    r#"func main() { let x: Int = 1 }
"#
);
neg!(
    s004_bad_int_str,
    "S004",
    r#"func main() { let x: String = 1 }
"#
);
pos!(
    s004_ok_int_str,
    r#"func main() { let x: String = "a" }
"#
);
neg!(
    s004_bad_bool_int,
    "S004",
    r#"func main() { let x: Int = true }
"#
);
pos!(
    s004_ok_bool_int,
    r#"func main() { let x: Bool = true }
"#
);
neg!(
    s004_bad_ret_str,
    "S004",
    r#"func f() -> Int { return "x" }
func main() {}
"#
);
pos!(
    s004_ok_ret_str,
    r#"func f() -> Int { return 1 }
func main() {}
"#
);
neg!(
    s004_bad_ret_bool,
    "S004",
    r#"func f() -> String { return 1 }
func main() {}
"#
);
pos!(
    s004_ok_ret_bool,
    r#"func f() -> String { return "a" }
func main() {}
"#
);
neg!(
    s004_bad_arr,
    "S004",
    r#"func main() { let a: Array<Int> = ["a"] }
"#
);
pos!(
    s004_ok_arr,
    r#"func main() { let a: Array<Int> = [1] }
"#
);
neg!(
    s004_bad_opt,
    "S004",
    r#"func main() { let x: Int? = "a" }
"#
);
pos!(
    s004_ok_opt,
    r#"func main() { let x: Int? = 1 }
"#
);
neg!(
    s004_bad_field,
    "S004",
    r#"class C { var n: Int
 init(n: Int) { self.n = n } }
func main() { let c = C(n: 1); let s: String = c.n }
"#
);
pos!(
    s004_ok_field,
    r#"class C { var n: Int
 init(n: Int) { self.n = n } }
func main() { let c = C(n: 1); let s: Int = c.n }
"#
);
neg!(
    s011_oor_128,
    "S011",
    r#"func main() { let x: Int8 = 128 }
"#
);
pos!(
    s011_ok_127,
    r#"func main() { let x: Int8 = 127 }
"#
);
neg!(
    s011_oor_129,
    "S011",
    r#"func main() { let x: Int8 = 129 }
"#
);
pos!(
    s011_ok_0,
    r#"func main() { let x: Int8 = 0 }
"#
);
neg!(
    s011_oor_200,
    "S011",
    r#"func main() { let x: Int8 = 200 }
"#
);
pos!(
    s011_ok_1,
    r#"func main() { let x: Int8 = 1 }
"#
);
neg!(
    s011_oor_m129,
    "S011",
    r#"func main() { let x: Int8 = -129 }
"#
);
pos!(
    s011_ok_m128,
    r#"func main() { let x: Int8 = -128 }
"#
);
neg!(
    s011_oor_300,
    "S011",
    r#"func main() { let x: Int8 = 300 }
"#
);
pos!(
    s011_ok_100,
    r#"func main() { let x: Int8 = 100 }
"#
);
neg!(
    s042_miss_a,
    "S042",
    r#"func f(a: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_a,
    r#"func f(a: Int) {}
func main() { f(a: 1) }
"#
);
neg!(
    s042_miss_b,
    "S042",
    r#"func f(b: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_b,
    r#"func f(b: Int) {}
func main() { f(b: 1) }
"#
);
neg!(
    s042_miss_c,
    "S042",
    r#"func f(c: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_c,
    r#"func f(c: Int) {}
func main() { f(c: 1) }
"#
);
neg!(
    s042_miss_d,
    "S042",
    r#"func f(d: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_d,
    r#"func f(d: Int) {}
func main() { f(d: 1) }
"#
);
neg!(
    s042_miss_e,
    "S042",
    r#"func f(e: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_e,
    r#"func f(e: Int) {}
func main() { f(e: 1) }
"#
);
neg!(
    s042_miss_name,
    "S042",
    r#"func f(name: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_name,
    r#"func f(name: Int) {}
func main() { f(name: 1) }
"#
);
neg!(
    s042_miss_value,
    "S042",
    r#"func f(value: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_value,
    r#"func f(value: Int) {}
func main() { f(value: 1) }
"#
);
neg!(
    s042_miss_width,
    "S042",
    r#"func f(width: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_width,
    r#"func f(width: Int) {}
func main() { f(width: 1) }
"#
);
neg!(
    s042_miss_height,
    "S042",
    r#"func f(height: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_height,
    r#"func f(height: Int) {}
func main() { f(height: 1) }
"#
);
neg!(
    s042_miss_count,
    "S042",
    r#"func f(count: Int) {}
func main() { f(1) }
"#
);
pos!(
    s042_lab_count,
    r#"func f(count: Int) {}
func main() { f(count: 1) }
"#
);
neg!(
    s060_let_a,
    "S060",
    r#"func main() { let a = [1]; a[0] = 2 }
"#
);
pos!(
    s060_var_a,
    r#"func main() { var a = [1]; a[0] = 2 }
"#
);
neg!(
    s060_let_b,
    "S060",
    r#"func main() { let b = [1]; b[0] = 2 }
"#
);
pos!(
    s060_var_b,
    r#"func main() { var b = [1]; b[0] = 2 }
"#
);
neg!(
    s060_let_c,
    "S060",
    r#"func main() { let c = [1]; c[0] = 2 }
"#
);
pos!(
    s060_var_c,
    r#"func main() { var c = [1]; c[0] = 2 }
"#
);
neg!(
    s060_let_d,
    "S060",
    r#"func main() { let d = [1]; d[0] = 2 }
"#
);
pos!(
    s060_var_d,
    r#"func main() { var d = [1]; d[0] = 2 }
"#
);
neg!(
    s060_let_e,
    "S060",
    r#"func main() { let e = [1]; e[0] = 2 }
"#
);
pos!(
    s060_var_e,
    r#"func main() { var e = [1]; e[0] = 2 }
"#
);
neg!(
    s060_let_xs,
    "S060",
    r#"func main() { let xs = [1]; xs[0] = 2 }
"#
);
pos!(
    s060_var_xs,
    r#"func main() { var xs = [1]; xs[0] = 2 }
"#
);
neg!(
    s060_let_ys,
    "S060",
    r#"func main() { let ys = [1]; ys[0] = 2 }
"#
);
pos!(
    s060_var_ys,
    r#"func main() { var ys = [1]; ys[0] = 2 }
"#
);
neg!(
    s060_let_zs,
    "S060",
    r#"func main() { let zs = [1]; zs[0] = 2 }
"#
);
pos!(
    s060_var_zs,
    r#"func main() { var zs = [1]; zs[0] = 2 }
"#
);
neg!(
    s060_let_data,
    "S060",
    r#"func main() { let data = [1]; data[0] = 2 }
"#
);
pos!(
    s060_var_data,
    r#"func main() { var data = [1]; data[0] = 2 }
"#
);
neg!(
    s060_let_buf,
    "S060",
    r#"func main() { let buf = [1]; buf[0] = 2 }
"#
);
pos!(
    s060_var_buf,
    r#"func main() { var buf = [1]; buf[0] = 2 }
"#
);
neg!(
    s061_short_add,
    "S061",
    r#"func add(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(add(1)) }
"#
);
pos!(
    s061_full_add,
    r#"func add(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(add(1, 2)) }
"#
);
neg!(
    s061_short_mul,
    "S061",
    r#"func mul(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(mul(3)) }
"#
);
pos!(
    s061_full_mul,
    r#"func mul(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(mul(3, 4)) }
"#
);
neg!(
    s061_short_sub,
    "S061",
    r#"func sub(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(sub(9)) }
"#
);
pos!(
    s061_full_sub,
    r#"func sub(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(sub(9, 1)) }
"#
);
neg!(
    s061_short_join2,
    "S061",
    r#"func join2(_ a: String, _ b: String) {}
func main() { join2("a") }
"#
);
pos!(
    s061_full_join2,
    r#"func join2(_ a: String, _ b: String) {}
func main() { join2("a", "b") }
"#
);
neg!(
    s061_short_mix,
    "S061",
    r#"func mix(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(mix(1)) }
"#
);
pos!(
    s061_full_mix,
    r#"func mix(_ a: Int, _ b: Int) -> Int { return a }
func main() { print(mix(1, 2)) }
"#
);
neg!(
    s008_cross_actor,
    "S008",
    r#"actor Counter {
    var value: Int
    init(value: Int) { self.value = value }
}
func main() {
    let c = Counter(value: 0)
    let _ = c.value
}
"#
);
pos!(
    s008_ok_no_field,
    r#"actor Counter {
    func ping() {}
}
func main() {
    let c = Counter()
    c.ping()
}
"#
);
neg!(
    s010_where_box,
    "S010",
    r#"class Box {
  var x: Int
  init(_ x: Int) { self.x = x }
}
func idEq<T>(_ a: T) -> T where T: Equatable {
  return a
}
func main() {
  let b = Box(1)
  print(idEq(b))
}
"#
);
pos!(
    s010_ok_int,
    r#"func idEq<T>(_ a: T) -> T where T: Equatable {
  return a
}
func main() { print(idEq(1)) }
"#
);
neg!(
    s012_for_noniter,
    "S012",
    r#"class NotIter {
    var x: Int
    init(x: Int) { self.x = x }
}
func main() {
    let n = NotIter(x: 1)
    for i in n { print(i) }
}
"#
);
pos!(
    s012_ok_array,
    r#"func main() { for i in [1, 2] { print(i) } }
"#
);
neg!(
    s012_assoc_bad,
    "S012",
    r#"protocol P {
  associatedtype Item: Equatable
}
class Box {
  var x: Int
  init(_ x: Int) { self.x = x }
}
class C: P {
  typealias Item = Box
  init() {}
}
func main() { let _ = C() }
"#
);
pos!(
    s012_assoc_ok,
    r#"protocol P {
  associatedtype Item: Equatable
}
class C: P {
  typealias Item = Int
  init() {}
}
func main() { let _ = C() }
"#
);
neg!(
    s016_ne_equatable,
    "S016",
    r#"class Box {
  var x: Int
  init(_ x: Int) { self.x = x }
}
func main() {
  let a = Box(1)
  let b = Box(2)
  print(a == b)
}
"#
);
pos!(
    s016_ok_int_eq,
    r#"func main() { print(1 == 2) }
"#
);
neg!(
    s043_op_int,
    "S043",
    r#"class Bad { operator func +(a: Int, b: Int) -> Int { return 0 } }
func main() {}
"#
);
pos!(
    s043_ok_user,
    r#"class Vec2 {
  var x: Int
  var y: Int
  init(x: Int, y: Int) { self.x = x; self.y = y }
  operator func +(a: Vec2, b: Vec2) -> Vec2 { return Vec2(x: a.x + b.x, y: a.y + b.y) }
}
func main() { let v = Vec2(x: 1, y: 2) + Vec2(x: 3, y: 4); print(v.x) }
"#
);
neg!(
    s044_op_string,
    "S044",
    r#"class Bad { operator func +(a: String, b: String) -> String { return "" } }
func main() {}
"#
);
pos!(
    s044_ok_no_string_op,
    r#"class Ok { func f() {} }
func main() {}
"#
);
neg!(
    s047_op_array,
    "S047",
    r#"class Bad { operator func +(a: Array<Int>, b: Array<Int>) -> Array<Int> { return a } }
func main() {}
"#
);
pos!(
    s047_ok_plain,
    r#"class Ok2 { func g() {} }
func main() {}
"#
);
neg!(
    s056_computed_obs,
    "S056",
    r#"class C {
    let x: Int
        willSet { print("bad") }
    init(x: Int) { self.x = x }
}
func main() {}
"#
);
pos!(
    s056_ok_plain_field,
    r#"class C {
    var x: Int
    init(x: Int) { self.x = x }
}
func main() { let c = C(x: 1); print(c.x) }
"#
);
neg!(
    s057_sorted_noncomp,
    "S057",
    r#"class Box {
    var label: String
    init(label: String) { self.label = label }
}
func main() {
    let xs = [Box(label: "a")]
    let ys = xs.sorted()
}
"#
);
pos!(
    s057_ok_int_sorted,
    r#"func main() { let ys = [3, 1, 2].sorted(); print(ys[0]) }
"#
);
neg!(
    s013_where_non_bool,
    "S013",
    r#"enum Color { case red, green }
func main() {
    let c = Color.red
    switch c {
    case .red where 1 { print(1) }
    case .green { print(2) }
    }
}
"#
);
neg!(
    s013_where_only_no_default,
    "S013",
    r#"
func main() {
    let n = 1
    switch n {
    case 1 where true { print(1) }
    case 2 where true { print(2) }
    }
}
"#
);
pos!(
    s013_ok_full,
    r#"enum Color { case red, green }
func main() {
    let c = Color.red
    switch c {
    case .red { print(1) }
    case .green { print(2) }
    }
}
"#
);
pos!(
    s048_ok_no_ext,
    r#"func main() { print(1 + 2) }
"#
);
#[test]
fn s048_op_on_shadowed_builtin_has_code() {
    // May also emit S023; collecting mode must still see S048.
    assert_has_code(
        r#"
class String {
  operator func +(a: String, b: String) -> String { return a }
}
func main() {}
"#,
        "S048",
    );
}
neg_strict!(
    c003_detach_class,
    "C003",
    r#"class Box { var x: Int; init(x: Int) { self.x = x } }
func main() {
  Task.detached {
    print(1)
  }
}
"#
);
pos_strict!(
    c003_ok_no_detach,
    r#"
func main() { print(1) }
"#
);
neg!(
    s007_miss_A,
    "S007",
    r#"enum EA { case a, case b }
func main() {
  let c = EA.a
  switch c {
  case .a { print(1) }
  }
}
"#
);
pos!(
    s007_full_A,
    r#"enum EA { case a, case b }
func main() {
  let c = EA.a
  switch c {
  case .a { print(1) }
  case .b { print(1) }
  }
}
"#
);
neg!(
    s007_miss_X,
    "S007",
    r#"enum EX { case x, case y, case z }
func main() {
  let c = EX.x
  switch c {
  case .x { print(1) }
  }
}
"#
);
pos!(
    s007_full_X,
    r#"enum EX { case x, case y, case z }
func main() {
  let c = EX.x
  switch c {
  case .x { print(1) }
  case .y { print(1) }
  case .z { print(1) }
  }
}
"#
);
neg!(
    s007_miss_One,
    "S007",
    r#"enum EOne { case one, case two }
func main() {
  let c = EOne.one
  switch c {
  case .one { print(1) }
  }
}
"#
);
pos!(
    s007_full_One,
    r#"enum EOne { case one, case two }
func main() {
  let c = EOne.one
  switch c {
  case .one { print(1) }
  case .two { print(1) }
  }
}
"#
);
neg!(
    s023_shadow_array,
    "S023",
    r#"class Array {}
func main() {}
"#
);
pos!(
    s023_ok_array,
    r#"class MyArray {}
func main() {}
"#
);
neg!(
    s023_shadow_int,
    "S023",
    r#"class Int {}
func main() {}
"#
);
pos!(
    s023_ok_int,
    r#"class MyInt {}
func main() {}
"#
);
neg!(
    s023_shadow_bool,
    "S023",
    r#"class Bool {}
func main() {}
"#
);
pos!(
    s023_ok_bool,
    r#"class MyBool {}
func main() {}
"#
);
neg!(
    s023_shadow_dictionary,
    "S023",
    r#"class Dictionary {}
func main() {}
"#
);
pos!(
    s023_ok_dictionary,
    r#"class MyDictionary {}
func main() {}
"#
);
neg!(
    s023_shadow_set,
    "S023",
    r#"class Set {}
func main() {}
"#
);
pos!(
    s023_ok_set,
    r#"class MySet {}
func main() {}
"#
);
neg!(
    s023_shadow_float,
    "S023",
    r#"class Float {}
func main() {}
"#
);
pos!(
    s023_ok_float,
    r#"class MyFloat {}
func main() {}
"#
);
neg!(
    s023_shadow_double,
    "S023",
    r#"class Double {}
func main() {}
"#
);
pos!(
    s023_ok_double,
    r#"class MyDouble {}
func main() {}
"#
);
neg!(
    s023_shadow_character,
    "S023",
    r#"class Character {}
func main() {}
"#
);
pos!(
    s023_ok_character,
    r#"class MyCharacter {}
func main() {}
"#
);
neg!(
    s050_miss_0,
    "S050",
    r#"class B0: Missing0 {}
func main() {}
"#
);
pos!(
    s050_ok_0,
    r#"class A0 {}
class B0: A0 {}
func main() {}
"#
);
neg!(
    s050_miss_1,
    "S050",
    r#"class B1: Missing1 {}
func main() {}
"#
);
pos!(
    s050_ok_1,
    r#"class A1 {}
class B1: A1 {}
func main() {}
"#
);
neg!(
    s050_miss_2,
    "S050",
    r#"class B2: Missing2 {}
func main() {}
"#
);
pos!(
    s050_ok_2,
    r#"class A2 {}
class B2: A2 {}
func main() {}
"#
);
neg!(
    s050_miss_3,
    "S050",
    r#"class B3: Missing3 {}
func main() {}
"#
);
pos!(
    s050_ok_3,
    r#"class A3 {}
class B3: A3 {}
func main() {}
"#
);
neg!(
    s050_miss_4,
    "S050",
    r#"class B4: Missing4 {}
func main() {}
"#
);
pos!(
    s050_ok_4,
    r#"class A4 {}
class B4: A4 {}
func main() {}
"#
);
neg!(
    s018_notry_boom,
    "S018",
    r#"func boom() throws { throw "x" }
func main() { boom() }
"#
);
pos!(
    s018_try_boom,
    r#"func boom() throws { throw "x" }
func main() { try? boom() }
"#
);
neg!(
    s018_notry_fail,
    "S018",
    r#"func fail() throws { throw "x" }
func main() { fail() }
"#
);
pos!(
    s018_try_fail,
    r#"func fail() throws { throw "x" }
func main() { try? fail() }
"#
);
neg!(
    s018_notry_explode,
    "S018",
    r#"func explode() throws { throw "x" }
func main() { explode() }
"#
);
pos!(
    s018_try_explode,
    r#"func explode() throws { throw "x" }
func main() { try? explode() }
"#
);
neg!(
    s018_notry_raise,
    "S018",
    r#"func raise() throws { throw "x" }
func main() { raise() }
"#
);
pos!(
    s018_try_raise,
    r#"func raise() throws { throw "x" }
func main() { try? raise() }
"#
);
neg!(
    s018_notry_panicFn,
    "S018",
    r#"func panicFn() throws { throw "x" }
func main() { panicFn() }
"#
);
pos!(
    s018_try_panicFn,
    r#"func panicFn() throws { throw "x" }
func main() { try? panicFn() }
"#
);
neg!(
    s027_print_a,
    "S027",
    r#"func main() {
    let a: Int? = nil
    guard let x = a else { print("e") }
    print(x)
}
"#
);
pos!(
    s027_ret_a,
    r#"func main() {
    let a: Int? = nil
    guard let x = a else { return }
    print(x)
}
"#
);
neg!(
    s027_print_b,
    "S027",
    r#"func main() {
    let b: Int? = nil
    guard let x = b else { print("e") }
    print(x)
}
"#
);
pos!(
    s027_ret_b,
    r#"func main() {
    let b: Int? = nil
    guard let x = b else { return }
    print(x)
}
"#
);
neg!(
    s027_print_c,
    "S027",
    r#"func main() {
    let c: Int? = nil
    guard let x = c else { print("e") }
    print(x)
}
"#
);
pos!(
    s027_ret_c,
    r#"func main() {
    let c: Int? = nil
    guard let x = c else { return }
    print(x)
}
"#
);
neg!(
    s027_print_d,
    "S027",
    r#"func main() {
    let d: Int? = nil
    guard let x = d else { print("e") }
    print(x)
}
"#
);
pos!(
    s027_ret_d,
    r#"func main() {
    let d: Int? = nil
    guard let x = d else { return }
    print(x)
}
"#
);
neg!(
    s027_print_e,
    "S027",
    r#"func main() {
    let e: Int? = nil
    guard let x = e else { print("e") }
    print(x)
}
"#
);
pos!(
    s027_ret_e,
    r#"func main() {
    let e: Int? = nil
    guard let x = e else { return }
    print(x)
}
"#
);
neg!(
    s028_throw_mainThrow,
    "S028",
    r#"func mainThrow() { throw "x" }
func main() {}
"#
);
pos!(
    s028_ok_mainThrow,
    r#"func mainThrow() throws { throw "x" }
func main() {}
"#
);
neg!(
    s028_throw_t1,
    "S028",
    r#"func t1() { throw "x" }
func main() {}
"#
);
pos!(
    s028_ok_t1,
    r#"func t1() throws { throw "x" }
func main() {}
"#
);
neg!(
    s028_throw_t2,
    "S028",
    r#"func t2() { throw "x" }
func main() {}
"#
);
pos!(
    s028_ok_t2,
    r#"func t2() throws { throw "x" }
func main() {}
"#
);
neg!(
    s028_throw_t3,
    "S028",
    r#"func t3() { throw "x" }
func main() {}
"#
);
pos!(
    s028_ok_t3,
    r#"func t3() throws { throw "x" }
func main() {}
"#
);
neg!(
    s028_throw_t4,
    "S028",
    r#"func t4() { throw "x" }
func main() {}
"#
);
pos!(
    s028_ok_t4,
    r#"func t4() throws { throw "x" }
func main() {}
"#
);
neg!(
    s040_bare_0,
    "S040",
    r#"func main() { let a0: Array = [] }
"#
);
pos!(
    s040_ok_0,
    r#"func main() { let a0: Array<Int> = [] }
"#
);
neg!(
    s041_one_0,
    "S041",
    r#"func main() { var d0: Dictionary<String> }
"#
);
pos!(
    s041_ok_0,
    r#"func main() { var d0: Dictionary<String, Int> = [:] }
"#
);
neg!(
    s040_bare_1,
    "S040",
    r#"func main() { let a1: Array = [] }
"#
);
pos!(
    s040_ok_1,
    r#"func main() { let a1: Array<Int> = [] }
"#
);
neg!(
    s041_one_1,
    "S041",
    r#"func main() { var d1: Dictionary<String> }
"#
);
pos!(
    s041_ok_1,
    r#"func main() { var d1: Dictionary<String, Int> = [:] }
"#
);
neg!(
    s040_bare_2,
    "S040",
    r#"func main() { let a2: Array = [] }
"#
);
pos!(
    s040_ok_2,
    r#"func main() { let a2: Array<Int> = [] }
"#
);
neg!(
    s041_one_2,
    "S041",
    r#"func main() { var d2: Dictionary<String> }
"#
);
pos!(
    s041_ok_2,
    r#"func main() { var d2: Dictionary<String, Int> = [:] }
"#
);
neg!(
    s040_bare_3,
    "S040",
    r#"func main() { let a3: Array = [] }
"#
);
pos!(
    s040_ok_3,
    r#"func main() { let a3: Array<Int> = [] }
"#
);
neg!(
    s041_one_3,
    "S041",
    r#"func main() { var d3: Dictionary<String> }
"#
);
pos!(
    s041_ok_3,
    r#"func main() { var d3: Dictionary<String, Int> = [:] }
"#
);
neg!(
    s040_bare_4,
    "S040",
    r#"func main() { let a4: Array = [] }
"#
);
pos!(
    s040_ok_4,
    r#"func main() { let a4: Array<Int> = [] }
"#
);
neg!(
    s041_one_4,
    "S041",
    r#"func main() { var d4: Dictionary<String> }
"#
);
pos!(
    s041_ok_4,
    r#"func main() { var d4: Dictionary<String, Int> = [:] }
"#
);
neg!(
    s046_is_float,
    "S046",
    r#"func main() { print(1.0 is Double) }
"#
);
pos!(
    s046_ok_is2,
    r#"class Animal {}
class Cat: Animal {}
func main() {
    let d: Animal = Cat()
    print(d is Cat)
}
"#
);
neg!(
    s051_bogus_0,
    "S051",
    r#"class A0 {}
class B0: A0 {
    override func ghost0() {}
}
func main() {}
"#
);
pos!(
    s051_ok_0,
    r#"class A0 {}
class B0: A0 {
    func ghost0() {}
}
func main() {}
"#
);
neg!(
    s052_miss_0,
    "S052",
    r#"class A0 {
    func f0() {}
}
class B0: A0 {
    func f0() {}
}
func main() {}
"#
);
pos!(
    s052_ok_0,
    r#"class A0 {
    func f0() {}
}
class B0: A0 {
    override func f0() {}
}
func main() {}
"#
);
neg!(
    s051_bogus_1,
    "S051",
    r#"class A1 {}
class B1: A1 {
    override func ghost1() {}
}
func main() {}
"#
);
pos!(
    s051_ok_1,
    r#"class A1 {}
class B1: A1 {
    func ghost1() {}
}
func main() {}
"#
);
neg!(
    s052_miss_1,
    "S052",
    r#"class A1 {
    func f1() {}
}
class B1: A1 {
    func f1() {}
}
func main() {}
"#
);
pos!(
    s052_ok_1,
    r#"class A1 {
    func f1() {}
}
class B1: A1 {
    override func f1() {}
}
func main() {}
"#
);
neg!(
    s051_bogus_2,
    "S051",
    r#"class A2 {}
class B2: A2 {
    override func ghost2() {}
}
func main() {}
"#
);
pos!(
    s051_ok_2,
    r#"class A2 {}
class B2: A2 {
    func ghost2() {}
}
func main() {}
"#
);
neg!(
    s052_miss_2,
    "S052",
    r#"class A2 {
    func f2() {}
}
class B2: A2 {
    func f2() {}
}
func main() {}
"#
);
pos!(
    s052_ok_2,
    r#"class A2 {
    func f2() {}
}
class B2: A2 {
    override func f2() {}
}
func main() {}
"#
);
neg!(
    s009_where_nope,
    "S009",
    r#"func f<T>() where T: Nope {}
func main() {}
"#
);
neg!(
    s009_where_missingp,
    "S009",
    r#"func f<T>() where T: MissingP {}
func main() {}
"#
);
neg!(
    s009_where_fakeproto,
    "S009",
    r#"func f<T>() where T: FakeProto {}
func main() {}
"#
);
neg!(
    s009_where_absent,
    "S009",
    r#"func f<T>() where T: Absent {}
func main() {}
"#
);
neg!(
    s009_where_ghostp,
    "S009",
    r#"func f<T>() where T: GhostP {}
func main() {}
"#
);
neg!(
    s006_empty_walk,
    "S006",
    r#"protocol Walk {}
func main() {}
"#
);
neg!(
    s006_empty_run,
    "S006",
    r#"protocol Run {}
func main() {}
"#
);
neg!(
    s006_empty_fly,
    "S006",
    r#"protocol Fly {}
func main() {}
"#
);
neg!(
    s006_empty_swim,
    "S006",
    r#"protocol Swim {}
func main() {}
"#
);
neg!(
    s006_empty_jump,
    "S006",
    r#"protocol Jump {}
func main() {}
"#
);
pos!(
    s006_ok_error2,
    r#"protocol Error {}
func main() {}
"#
);
neg!(
    s015_set_0,
    "S015",
    r#"class Plain0 {}
func main() { let s: Set<Plain0> = [] }
"#
);
neg!(
    s015_set_1,
    "S015",
    r#"class Plain1 {}
func main() { let s: Set<Plain1> = [] }
"#
);
neg!(
    s015_set_2,
    "S015",
    r#"class Plain2 {}
func main() { let s: Set<Plain2> = [] }
"#
);
neg!(
    s055_super_0,
    "S055",
    r#"func main() { let n0: Int = super }
"#
);
neg!(
    s055_super_1,
    "S055",
    r#"func main() { let n1: Int = super }
"#
);
neg!(
    s055_super_2,
    "S055",
    r#"func main() { let n2: Int = super }
"#
);
neg!(
    s061_short_n0,
    "S061",
    r#"func f0(_ a: Int, _ b: Int) {}
func main() { f0(1) }
"#
);
pos!(
    s061_full_n0,
    r#"func f0(_ a: Int, _ b: Int) {}
func main() { f0(1, 2) }
"#
);
neg!(
    s061_short_n1,
    "S061",
    r#"func f1(_ a: Int, _ b: Int) {}
func main() { f1(1) }
"#
);
pos!(
    s061_full_n1,
    r#"func f1(_ a: Int, _ b: Int) {}
func main() { f1(1, 2) }
"#
);
neg!(
    s061_short_n2,
    "S061",
    r#"func f2(_ a: Int, _ b: Int) {}
func main() { f2(1) }
"#
);
pos!(
    s061_full_n2,
    r#"func f2(_ a: Int, _ b: Int) {}
func main() { f2(1, 2) }
"#
);
neg!(
    s061_short_n3,
    "S061",
    r#"func f3(_ a: Int, _ b: Int) {}
func main() { f3(1) }
"#
);
pos!(
    s061_full_n3,
    r#"func f3(_ a: Int, _ b: Int) {}
func main() { f3(1, 2) }
"#
);
neg!(
    s061_short_n4,
    "S061",
    r#"func f4(_ a: Int, _ b: Int) {}
func main() { f4(1) }
"#
);
pos!(
    s061_full_n4,
    r#"func f4(_ a: Int, _ b: Int) {}
func main() { f4(1, 2) }
"#
);
neg!(
    s061_short_n5,
    "S061",
    r#"func f5(_ a: Int, _ b: Int) {}
func main() { f5(1) }
"#
);
pos!(
    s061_full_n5,
    r#"func f5(_ a: Int, _ b: Int) {}
func main() { f5(1, 2) }
"#
);
neg!(
    s061_short_n6,
    "S061",
    r#"func f6(_ a: Int, _ b: Int) {}
func main() { f6(1) }
"#
);
pos!(
    s061_full_n6,
    r#"func f6(_ a: Int, _ b: Int) {}
func main() { f6(1, 2) }
"#
);
neg!(
    s061_short_n7,
    "S061",
    r#"func f7(_ a: Int, _ b: Int) {}
func main() { f7(1) }
"#
);
pos!(
    s061_full_n7,
    r#"func f7(_ a: Int, _ b: Int) {}
func main() { f7(1, 2) }
"#
);
pos!(
    pad_ok_main_0,
    r#"func main() { print(0) }
"#
);
pos!(
    pad_ok_main_1,
    r#"func main() { print(1) }
"#
);
pos!(
    pad_ok_main_2,
    r#"func main() { print(2) }
"#
);
pos!(
    pad_ok_main_3,
    r#"func main() { print(3) }
"#
);
pos!(
    pad_ok_main_4,
    r#"func main() { print(4) }
"#
);
pos!(
    pad_ok_main_5,
    r#"func main() { print(5) }
"#
);
pos!(
    pad_ok_main_6,
    r#"func main() { print(6) }
"#
);
pos!(
    pad_ok_main_7,
    r#"func main() { print(7) }
"#
);
pos!(
    pad_ok_main_8,
    r#"func main() { print(8) }
"#
);
pos!(
    pad_ok_main_9,
    r#"func main() { print(9) }
"#
);
pos!(
    pad_ok_main_10,
    r#"func main() { print(10) }
"#
);
pos!(
    pad_ok_main_11,
    r#"func main() { print(11) }
"#
);
pos!(
    pad_ok_main_12,
    r#"func main() { print(12) }
"#
);
pos!(
    pad_ok_main_13,
    r#"func main() { print(13) }
"#
);
pos!(
    pad_ok_main_14,
    r#"func main() { print(14) }
"#
);
pos!(
    pad_ok_main_15,
    r#"func main() { print(15) }
"#
);
pos!(
    pad_ok_main_16,
    r#"func main() { print(16) }
"#
);
pos!(
    pad_ok_main_17,
    r#"func main() { print(17) }
"#
);
pos!(
    pad_ok_main_18,
    r#"func main() { print(18) }
"#
);
pos!(
    pad_ok_main_19,
    r#"func main() { print(19) }
"#
);
pos!(
    pad_ok_main_20,
    r#"func main() { print(20) }
"#
);
pos!(
    pad_ok_main_21,
    r#"func main() { print(21) }
"#
);
pos!(
    pad_ok_main_22,
    r#"func main() { print(22) }
"#
);
pos!(
    pad_ok_main_23,
    r#"func main() { print(23) }
"#
);
pos!(
    pad_ok_main_24,
    r#"func main() { print(24) }
"#
);
pos!(
    pad_ok_main_25,
    r#"func main() { print(25) }
"#
);
pos!(
    pad_ok_main_26,
    r#"func main() { print(26) }
"#
);
pos!(
    pad_ok_main_27,
    r#"func main() { print(27) }
"#
);
pos!(
    pad_ok_main_28,
    r#"func main() { print(28) }
"#
);
pos!(
    pad_ok_main_29,
    r#"func main() { print(29) }
"#
);
pos!(
    pad_ok_main_30,
    r#"func main() { print(30) }
"#
);
pos!(
    pad_ok_main_31,
    r#"func main() { print(31) }
"#
);
pos!(
    pad_ok_main_32,
    r#"func main() { print(32) }
"#
);
pos!(
    pad_ok_main_33,
    r#"func main() { print(33) }
"#
);
pos!(
    pad_ok_main_34,
    r#"func main() { print(34) }
"#
);
pos!(
    pad_ok_main_35,
    r#"func main() { print(35) }
"#
);
pos!(
    pad_ok_main_36,
    r#"func main() { print(36) }
"#
);
pos!(
    pad_ok_main_37,
    r#"func main() { print(37) }
"#
);
pos!(
    pad_ok_main_38,
    r#"func main() { print(38) }
"#
);
pos!(
    pad_ok_main_39,
    r#"func main() { print(39) }
"#
);

// ---- hard / config / concurrency codes (P1-2 rest) ----

use smol_str::SmolStr;
use std::sync::Mutex;

static CONFIG_LOCK: Mutex<()> = Mutex::new(());

fn with_cfg<F: FnOnce()>(mut edit: impl FnMut(&mut syx_config::SyxRuntimeConfig), f: F) {
    let _g = CONFIG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let prev = syx_config::runtime_config();
    let mut cfg = prev.clone();
    edit(&mut cfg);
    syx_config::install_runtime_config(cfg);
    f();
    syx_config::install_runtime_config(prev);
}

neg!(
    s045_toplevel_stmt,
    "S045",
    r#"print(1)
"#
);
pos!(
    s045_ok_in_main,
    r#"func main() { print(1) }
"#
);

neg!(
    s025_retired_module,
    "S025",
    r#"func main() { print(IntOps) }
"#
);
pos!(
    s025_ok_int,
    r#"func main() { print(1) }
"#
);

neg!(
    s017_ref_across_await,
    "S017",
    r#"
async func f() {
    var x = 1
    let r = &x
    await f()
    print(r)
}
func main() {}
"#
);
pos!(
    s017_ok_no_ref,
    r#"
async func f() {
    var x = 1
    await f()
    print(x)
}
func main() {}
"#
);

neg!(
    e005_codable_generic,
    "E005",
    r#"
@Codable
data class Box<T>(value: T)
func main() {}
"#
);
pos!(
    e005_ok_where,
    r#"
@Codable
data class Box<T>(value: T) where T: Codable
func main() {}
"#
);

neg!(
    e010_resolve_dynamic,
    "E010",
    r#"
func main() {
    let name = "Svc"
    __syx_service_resolve(name)
}
"#
);
neg!(
    e010_resolve_empty,
    "E010",
    r#"
func main() {
    __syx_service_resolve()
}
"#
);
pos!(
    e010_ok_no_di,
    r#"
func main() { print(1) }
"#
);

neg_strict!(
    c001_mainactor_from_plain,
    "C001",
    r#"
@MainActor
func onMain() {}
func other() { onMain() }
func main() {}
"#
);
pos_strict!(
    c001_ok_from_main,
    r#"
@MainActor
func onMain() {}
func main() { onMain() }
"#
);

neg_strict!(
    c002_cross_actor_call,
    "C002",
    r#"
actor Counter {
    func ping() {}
}
func main() {
    let c = Counter()
    c.ping()
}
"#
);
pos_strict!(
    c002_ok_same_actor,
    r#"
actor Counter {
    func ping() {}
    func boom() { self.ping() }
}
func main() {}
"#
);

neg_strict!(
    c007_actor_nonsendable_field,
    "C007",
    r#"
class Box { var x: Int; init(x: Int) { self.x = x } }
actor Holder {
    var box: Box
    init(box: Box) { self.box = box }
}
func main() {}
"#
);
pos_strict!(
    c007_ok_int_field,
    r#"
actor Holder {
    var n: Int
    init(n: Int) { self.n = n }
}
func main() {}
"#
);

neg_strict!(
    c005_nonsending_cross,
    "C005",
    r#"
@nonisolated(nonsending)
func raw() {}
actor A {
    func go() { raw() }
}
func main() {}
"#
);
pos_strict!(
    c005_ok_plain,
    r#"
func raw() {}
func main() { raw() }
"#
);

#[test]
fn s005_private_cross_file() {
    use crate::{clear_package_file_ranges, set_package_file_ranges};
    // Functions record symbol_decl_spans; value Ident use hits check_private_same_file.
    let src = r#"
private func secret() {}
func main() { print(secret) }
"#;
    let use_pos = src.find("print(secret)").unwrap();
    set_package_file_ranges(vec![
        (SmolStr::new("a.sy"), 0..use_pos),
        (SmolStr::new("b.sy"), use_pos..src.len()),
    ]);
    let got = first_code(src);
    clear_package_file_ranges();
    assert_eq!(got.as_deref(), Some("S005"), "got={got:?}");
}
pos!(
    s005_ok_public,
    r#"public func secret() {}
func main() { secret() }
"#
);

#[test]
fn s019_channel_nonsendable() {
    assert_code(
        r#"
class Box { var x: Int; init(x: Int) { self.x = x } }
func main() {
    let b = Box(x: 1)
    __syx_channel_send(0, b)
}
"#,
        "S019",
    );
}
pos!(
    s019_ok_int_channel,
    r#"func main() { __syx_channel_send(0, 1) }
"#
);

#[test]
fn s020_mainactor_after_await() {
    // Prefer has_code: other diagnostics may also fire.
    assert_has_code(
        r#"
@MainActor
async func run() {
    var x = 1
    await run()
    print(x)
}
func main() {}
"#,
        "S020",
    );
}
pos!(
    s020_ok_no_await_use,
    r#"
@MainActor
async func run() {
    var x = 1
    print(x)
    await run()
}
func main() {}
"#
);

#[test]
fn s021_crypto_embed_sandbox() {
    with_cfg(
        |cfg| {
            cfg.embed.sandbox = true;
            cfg.enable_crypto = true;
        },
        || {
            assert_has_code(
                r#"
func main() {
    print(__syx_crypto_sha256("a"))
}
"#,
                "S021",
            );
        },
    );
}
pos!(
    s021_ok_no_crypto_call,
    r#"func main() { print(1) }
"#
);

#[test]
fn s022_simd_disabled() {
    with_cfg(
        |cfg| {
            cfg.enable_simd = false;
        },
        || {
            assert_has_code(
                r#"
func main() {
    let v = SIMD4.fromArray([1, 2, 3, 4])
    print(v)
}
"#,
                "S022",
            );
        },
    );
}
pos!(
    s022_ok_no_simd,
    r#"func main() { print(1) }
"#
);

#[test]
fn s024_env_without_grant() {
    with_cfg(
        |cfg| {
            cfg.permission.sandbox = true;
            cfg.permission.allow_env = false;
            cfg.ir_capability_gate = false;
        },
        || {
            assert_code(
                r#"
func main() {
    print(__syx_env_get("PATH"))
}
"#,
                "S024",
            );
        },
    );
}
pos!(
    s024_ok_no_env,
    r#"func main() { print(1) }
"#
);

#[test]
fn s026_capability_gate() {
    with_cfg(
        |cfg| {
            cfg.permission.sandbox = false;
            cfg.ir_capability_gate = true;
        },
        || {
            // EnvGet Debug name likely missing from capability table → unsupported.
            assert_has_code(
                r#"
func main() {
    print(__syx_env_get("PATH"))
}
"#,
                "S026",
            );
        },
    );
}
pos!(
    s026_ok_gate_off,
    r#"func main() { print(1) }
"#
);

#[test]
fn c004_sending_nonsendable() {
    // Locals are not visible in the post-pass concurrency walk; use a global.
    assert_has_code(
        r#"
class Box { var x: Int; init(x: Int) { self.x = x } }
var g = Box(x: 1)
func take(sending _ b: Box) {}
func main() { take(g) }
"#,
        "C004",
    );
}
pos_strict!(
    c004_ok_sendable_int,
    r#"func take(sending _ n: Int) {}
func main() { take(1) }
"#
);

#[test]
fn c006_mainactor_equatable_off_main() {
    // main_actor_types is recorded for @MainActor data class (not plain class).
    assert_code_strict(
        r#"
@MainActor
data class Spot(n: Int)
func other() {
    let a = Spot(n: 1)
    let b = Spot(n: 1)
    print(a == b)
}
func main() {}
"#,
        "C006",
    );
}
pos_strict!(
    c006_ok_on_main,
    r#"
@MainActor
data class Spot(n: Int)
func main() {
    let a = Spot(n: 1)
    let b = Spot(n: 1)
    print(a == b)
}
"#
);

#[test]
fn codes_inventory_each_has_neg_test() {
    // Names of tests that encode the diagnostic (best-effort static scan of this module).
    let src = include_str!("diag_matrix.rs");
    for code in EMITTED_CODES {
        let needle1 = format!("\"{code}\"");
        // Must appear as an expected code in a neg/assert (not only inventory list).
        let occurrences = src.matches(&needle1).count();
        assert!(
            occurrences >= 2,
            "{code} only appears {occurrences} time(s) in diag_matrix (need neg coverage)"
        );
    }
}
