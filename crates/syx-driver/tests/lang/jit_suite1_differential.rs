//! JIT Suite-1/2 differential vs interpreter (tier-2; J0–J3).
//!
//! Enable via `SYX_JIT_TIER2=1`, config/`--jit`, or (J3) production default on.
//! Pure arith / branch / nested call / Print / ConstStr / CallHost(Int) / LoadGlobal
//! must compile+invoke native where Suite-2/3 supports them.
//! DictBuild / SetBuild / ArrayBuild still deopt (observable reason).

use std::path::PathBuf;
use std::sync::Mutex;

use syx_driver::{compile_file_with_options, DriverOptions};
use syx_runtime_core::Value;
use syx_vm::WasmVM;

fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/jit_suite1")
        .join(name)
}

fn compile_prog(name: &str) -> syx_codegen::CompiledProgram {
    let path = fixture(name);
    let unit = compile_file_with_options(&path, &DriverOptions::default())
        .unwrap_or_else(|e| panic!("compile {}: {e}", path.display()));
    assert!(
        unit.program.mir_module.is_some(),
        "expected mir_module for JIT"
    );
    unit.program
}

fn find_fn<'a>(
    program: &'a syx_codegen::CompiledProgram,
    name: &str,
) -> &'a syx_codegen::FunctionUnit {
    program
        .functions
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("missing function {name}"))
}

fn run_interp(program: &syx_codegen::CompiledProgram, name: &str, args: &[Value]) -> Value {
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "0");
    std::env::remove_var("SYX_JIT_FASTPATH");
    syx_vm::reset_jit_env_gates();
    let mut vm = WasmVM::new();
    let func = find_fn(program, name);
    let v = vm
        .run_function_with_args(func, program, args)
        .expect("interpreter run");
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
    v
}

fn run_jit(program: &syx_codegen::CompiledProgram, name: &str, args: &[Value]) -> (Value, WasmVM) {
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "1");
    std::env::remove_var("SYX_JIT_FASTPATH");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let mut vm = WasmVM::new();
    let func = find_fn(program, name);
    let v = vm
        .run_function_with_args(func, program, args)
        .expect("jit run");
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
    (v, vm)
}

/// J0 nail: config `--jit` path (env unset) still compiles + invokes native.
fn run_jit_via_config(
    program: &syx_codegen::CompiledProgram,
    name: &str,
    args: &[Value],
) -> (Value, WasmVM) {
    let _g = env_lock();
    std::env::remove_var("SYX_JIT_TIER2");
    std::env::remove_var("SYX_JIT_FASTPATH");
    let mut cfg = syx_config::SyxRuntimeConfig::default();
    cfg.jit_tier2 = true;
    syx_config::install_runtime_config(cfg);
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let mut vm = WasmVM::new();
    let func = find_fn(program, name);
    let v = vm
        .run_function_with_args(func, program, args)
        .expect("jit via config");
    syx_config::install_runtime_config(syx_config::SyxRuntimeConfig::default());
    syx_vm::reset_jit_env_gates();
    (v, vm)
}

fn assert_i32(v: &Value, expect: i32) {
    assert_eq!(v.as_i32(), expect, "value={v:?}");
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_arith_exact() {
    let program = compile_prog("arith.sy");
    let interp = run_interp(&program, "compute", &[]);
    let (jit, vm) = run_jit(&program, "compute", &[]);
    assert_i32(&interp, 15);
    assert_eq!(interp.as_i32(), jit.as_i32());
    assert!(vm.jit_native_call_count() >= 1, "expected native invoke");
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_config_enables_without_env() {
    let program = compile_prog("arith.sy");
    let interp = run_interp(&program, "compute", &[]);
    let (jit, vm) = run_jit_via_config(&program, "compute", &[]);
    assert_eq!(interp.as_i32(), jit.as_i32());
    assert!(
        vm.jit_native_call_count() >= 1,
        "expected native invoke via config/--jit without SYX_JIT_TIER2"
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_branch_exact() {
    let program = compile_prog("branch.sy");
    let interp = run_interp(&program, "branch", &[]);
    let (jit, vm) = run_jit(&program, "branch", &[]);
    assert_i32(&interp, 1);
    assert_eq!(interp.as_i32(), jit.as_i32());
    assert!(vm.jit_native_call_count() >= 1);
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_nested_exact() {
    let program = compile_prog("call_nested.sy");
    let interp = run_interp(&program, "nest", &[Value::I32(1)]);
    let (jit, vm) = run_jit(&program, "nest", &[Value::I32(1)]);
    assert_i32(&interp, 3);
    assert_eq!(interp.as_i32(), jit.as_i32());
    assert!(vm.jit_native_call_count() >= 1);
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_print_natives() {
    let program = compile_prog("print_deopt.sy");
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "1");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let mut vm = WasmVM::new();
    let func = find_fn(&program, "main");
    let _ = vm
        .run_function_with_args(func, &program, &[])
        .expect("print runs");
    assert!(
        vm.jit_native_ready("main") || vm.jit_native_call_count() >= 1,
        "expected Print Suite-2 native, deopt={:?} native={}",
        vm.jit_last_deopt_reason(),
        vm.jit_native_call_count()
    );
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_callhost_natives_int() {
    let program = compile_prog("callhost_deopt.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    let has_callhost = main
        .blocks
        .iter()
        .flat_map(|b| b.instructions.iter())
        .chain(main.instructions.iter())
        .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)));
    assert!(has_callhost, "callhost fixture must contain CallHost");
    let (v, vm) = run_jit(&program, "main", &[]);
    assert!(
        matches!(v, Value::I32(_) | Value::I64(_)),
        "expected Int from time_now_ms, got {v:?}"
    );
    assert!(v.as_i32() > 0, "expected positive epoch ms, got {}", v.as_i32());
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected CallHost trampoline native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_conststr_natives() {
    let program = compile_prog("conststr_deopt.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    let has_conststr = main
        .blocks
        .iter()
        .flat_map(|b| b.instructions.iter())
        .chain(main.instructions.iter())
        .any(|i| matches!(i.op, syx_mir::MirOp::ConstStr(_)));
    assert!(has_conststr, "conststr fixture must contain ConstStr");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_eq!(interp.as_str(), "hi");
    assert_eq!(jit.as_str(), "hi", "ConstStr native must materialize String");
    assert!(vm.jit_native_call_count() >= 1);
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_arraybuild_deopts() {
    let program = compile_prog("arraybuild_deopt.sy");
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "1");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let mut vm = WasmVM::new();
    let func = find_fn(&program, "main");
    let v = vm
        .run_function_with_args(func, &program, &[])
        .expect("ArrayBuild runs on interpreter after deopt");
    let len = Value::materialize_array(v.clone())
        .map(|a| a.len())
        .unwrap_or(0);
    assert_eq!(len, 2, "expected array of length 2, got {v:?}");
    assert!(
        vm.jit_deopt_count() >= 1,
        "expected deopt for ArrayBuild, got reason={:?}",
        vm.jit_last_deopt_reason()
    );
    let reason = vm.jit_last_deopt_reason().unwrap_or("");
    assert!(
        reason.contains("UnsupportedMirOp(ArrayBuild") || reason.contains("ArrayBuild"),
        "reason={reason}"
    );
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_dictbuild_deopts() {
    let program = compile_prog("dictbuild_deopt.sy");
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "1");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let mut vm = WasmVM::new();
    let func = find_fn(&program, "main");
    let v = vm
        .run_function_with_args(func, &program, &[])
        .expect("DictBuild runs on interpreter after deopt");
    let n = Value::materialize_dict(v.clone())
        .map(|d| d.len())
        .unwrap_or(0);
    assert!(n >= 1, "expected dict with >=1 entry, got n={n} v={v:?}");
    assert!(
        vm.jit_deopt_count() >= 1,
        "expected deopt for DictBuild, got reason={:?}",
        vm.jit_last_deopt_reason()
    );
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_setbuild_deopts() {
    let program = compile_prog("setbuild_deopt.sy");
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "1");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let mut vm = WasmVM::new();
    let func = find_fn(&program, "main");
    let v = vm
        .run_function_with_args(func, &program, &[])
        .expect("SetBuild runs on interpreter after deopt");
    assert!(!matches!(v, Value::Nil), "expected Set value, got {v:?}");
    assert!(
        vm.jit_deopt_count() >= 1,
        "expected deopt for SetBuild, got reason={:?}",
        vm.jit_last_deopt_reason()
    );
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_loadglobal_natives() {
    let program = compile_prog("loadglobal_deopt.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    let has_loadglobal = main
        .blocks
        .iter()
        .flat_map(|b| b.instructions.iter())
        .chain(main.instructions.iter())
        .any(|i| matches!(i.op, syx_mir::MirOp::LoadGlobal(_)));
    assert!(has_loadglobal, "loadglobal fixture must contain LoadGlobal");
    let _g = env_lock();
    std::env::set_var("SYX_JIT_TIER2", "1");
    syx_vm::reset_jit_env_gates();
    syx_cranelift_jit::invalidate_jit_cache();
    let mut vm = WasmVM::new();
    // Seed scalar global slot so trampoline round-trips without module init.
    vm.globals = vec![Value::I32(7)];
    let func = find_fn(&program, "main");
    let v = vm
        .run_function_with_args(func, &program, &[])
        .expect("LoadGlobal native");
    assert_eq!(v.as_i32(), 7, "expected seeded global 7, got {v:?}");
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected LoadGlobal native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
    std::env::remove_var("SYX_JIT_TIER2");
    syx_vm::reset_jit_env_gates();
}
