//! Generic class constructors, enum payload switches, protocol constraints,
//! `String` conversion in string building, static members, and a small
//! interpreter/JIT print differential.

use std::io::Write;
use std::sync::Mutex;

use syx_driver::DriverOptions;

fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn run_src_unlocked(src: &str) -> (i32, Vec<String>) {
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

fn run_interp(src: &str) -> (i32, Vec<String>) {
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "0");
    syx_vm::reset_jit_env_gates();
    let out = run_src_unlocked(src);
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
    out
}

fn lines_of(printed: &[String]) -> Vec<&str> {
    printed.iter().map(|s| s.trim()).collect()
}

fn run_wasm(src: &str) -> (i32, Vec<String>) {
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "0");
    syx_vm::reset_jit_env_gates();
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    let path = f.into_temp_path().keep().expect("keep");
    let out = syx_driver::run_wasm_source_printed(&path, "main", &DriverOptions::default());
    let _ = std::fs::remove_file(&path);
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
    out.unwrap_or_else(|e| {
        panic!(
            "wasm expected Ok, got {}:{}",
            e.code.as_deref().unwrap_or("?"),
            e.message
        )
    })
}

#[test]
fn generic_class_labeled_init_reads_field() {
    let (code, printed) = run_interp(
        r#"
class Box<T> {
    var v: T
    init(v: T) { self.v = v }
}
func main() {
    print(Box(v: 1).v)
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(lines_of(&printed), vec!["1"], "printed={printed:?}");
}

#[test]
fn associated_enum_switch_scales_payload() {
    let (code, printed) = run_interp(
        r#"
enum S { case c(Double) }
func a(_ s: S) -> Double {
    switch s {
        case .c(let r): return r * 2.0
    }
}
func main() {
    print(a(S.c(1.5)))
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    // Whole-valued floats print like `print(3.0)` (`3`, not `3.0`).
    assert_eq!(lines_of(&printed), vec!["3"], "printed={printed:?}");
}

#[test]
fn generic_protocol_constraint_method() {
    let (code, printed) = run_interp(
        r#"
protocol Named { func name() -> String }
func greet<T: Named>(_ x: T) -> String { return "hi " + x.name() }
struct P: Named { func name() -> String { "Ada" } }
func main() {
    print(greet(P()))
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(lines_of(&printed), vec!["hi Ada"], "printed={printed:?}");
}

#[test]
fn string_compound_assign_from_int() {
    let (code, printed) = run_interp(
        r#"
func main() {
    var s = ""
    let i = 1
    s += String(i)
    print(s)
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(lines_of(&printed), vec!["1"], "printed={printed:?}");
}

#[test]
fn static_method_and_static_let() {
    let (code, printed) = run_interp(
        r#"
struct C {
    static func two() -> Int { 2 }
    static let k = 1
}
func main() {
    print(C.two())
    print(C.k)
}
"#,
    );
    assert_eq!(code, 0, "printed={printed:?}");
    assert_eq!(lines_of(&printed), vec!["2", "1"], "printed={printed:?}");
}

#[test]
fn wasm_call_super_matches_interpreter() {
    let src = r#"
class Base {
    func speak() -> Int { return 1 }
}
class Mid: Base {
    override func speak() -> Int { return 10 + super.speak() }
}
func main() {
    print(Mid().speak())
}
"#;
    let (interp_code, interp_printed) = run_interp(src);
    let (wasm_code, wasm_printed) = run_wasm(src);
    assert_eq!(interp_code, 0, "interp={interp_printed:?}");
    assert_eq!(
        lines_of(&interp_printed),
        vec!["11"],
        "interp={interp_printed:?}"
    );
    assert_eq!(wasm_code, 0, "wasm={wasm_printed:?}");
    assert_eq!(
        lines_of(&wasm_printed),
        lines_of(&interp_printed),
        "wasm CallSuper diverged from interpreter"
    );
}

#[test]
fn wasm_call_super_init_matches_interpreter() {
    let src = r#"
class Base {
    var n: Int
    init(n: Int) { self.n = n }
}
class Child: Base {
    var tag: Int
    init(n: Int, tag: Int) {
        self.tag = tag
        super.init(n: n)
    }
    func sum() -> Int { return self.n + self.tag }
}
func main() {
    print(Child(n: 40, tag: 2).sum())
}
"#;
    let (interp_code, interp_printed) = run_interp(src);
    let (wasm_code, wasm_printed) = run_wasm(src);
    assert_eq!(interp_code, 0, "interp={interp_printed:?}");
    assert_eq!(
        lines_of(&interp_printed),
        vec!["42"],
        "interp={interp_printed:?}"
    );
    assert_eq!(wasm_code, 0, "wasm={wasm_printed:?}");
    assert_eq!(
        lines_of(&wasm_printed),
        lines_of(&interp_printed),
        "wasm super.init diverged from interpreter"
    );
}

#[test]
fn jit_bool_and_sorted_by_match_interpreter() {
    let src = r#"
func main() {
    print(3 > 2)
    print([3, 1, 2].sorted(by: { $0 > $1 }))
}
"#;
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "0");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let (interp_code, interp_printed) = run_src_unlocked(src);
    assert_eq!(interp_code, 0, "interp printed={interp_printed:?}");

    std::env::set_var("SYX_JIT_TIER2", "1");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    syx_cranelift_jit::begin_jit_print_capture();
    let (jit_code, vm_printed) = run_src_unlocked(src);
    let captured = syx_cranelift_jit::take_jit_print_capture();
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();

    assert_eq!(
        jit_code, 0,
        "jit vm_printed={vm_printed:?} captured={captured:?}"
    );
    assert!(
        !captured.is_empty(),
        "JIT print did not reach the native printer (vm_printed={vm_printed:?})"
    );
    let jit_lines: Vec<&str> = captured.iter().map(|s| s.trim()).collect();
    assert_eq!(lines_of(&interp_printed), vec!["true", "[3, 2, 1]"]);
    assert_eq!(
        jit_lines,
        vec!["true", "[3, 2, 1]"],
        "vm_printed={vm_printed:?} captured={captured:?}"
    );
}
