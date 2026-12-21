//! JIT Suite-1/2 differential vs interpreter (tier-2; J0–J3).
//!
//! Enable via `SYX_JIT_TIER2=1`, config/`--jit`, or (J3) production default on.
//! Pure arith / branch / nested call / Print / ConstStr / CallHost(Int) / LoadGlobal
//! must compile+invoke native where Suite-2/3 supports them.
//! DictBuild / SetBuild / for-in (MakeIterator+IteratorNext) native via heap bridge.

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
    assert!(
        v.as_i32() > 0,
        "expected positive epoch ms, got {}",
        v.as_i32()
    );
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
    assert_eq!(
        jit.as_str(),
        "hi",
        "ConstStr native must materialize String"
    );
    assert!(vm.jit_native_call_count() >= 1);
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_arraybuild_natives() {
    let program = compile_prog("arraybuild_deopt.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    let interp_len = Value::materialize_array(interp.clone())
        .map(|a| a.len())
        .unwrap_or(0);
    let jit_len = Value::materialize_array(jit.clone())
        .map(|a| a.len())
        .unwrap_or(0);
    assert_eq!(interp_len, 2);
    assert_eq!(jit_len, 2, "ArrayBuild native must materialize len-2 array");
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected ArrayBuild native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_arrayget_natives() {
    let program = compile_prog("arrayget_native.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 20);
    assert_eq!(interp.as_i32(), jit.as_i32());
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected ArrayGet native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_math_min_host_exact() {
    let program = compile_prog("math_min_host.sy");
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
    // Math.min → SyxHost.int_min CallHost (or inlined callee with CallHost).
    let any_callhost = has_callhost
        || mir.functions.iter().any(|f| {
            f.blocks
                .iter()
                .flat_map(|b| b.instructions.iter())
                .chain(f.instructions.iter())
                .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
        });
    assert!(
        any_callhost,
        "math_min fixture must contain CallHost somewhere"
    );
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 5);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "Math.min JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main") || vm.jit_deopt_count() >= 1,
        "expected native or honest deopt, deopt={:?} native={}",
        vm.jit_last_deopt_reason(),
        vm.jit_native_call_count()
    );
    // Prefer native when main itself is Suite-safe; if only callee deopts, values still match.
    if vm.jit_deopt_count() == 0 {
        assert!(vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"));
    }
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_setbuild_natives() {
    let program = compile_prog("setbuild_deopt.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    let interp_n = match Value::resolve_heap_slot(&interp) {
        Value::Set(s) => s.len(),
        _ => 0,
    };
    let jit_n = match Value::resolve_heap_slot(&jit) {
        Value::Set(s) => s.len(),
        _ => 0,
    };
    assert!(interp_n >= 2, "interp set size={interp_n}");
    assert_eq!(interp_n, jit_n, "SetBuild native must match interpreter");
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected SetBuild native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_for_in_array_natives() {
    let program = compile_prog("for_in_array.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    let has_iter = main
        .blocks
        .iter()
        .flat_map(|b| b.instructions.iter())
        .chain(main.instructions.iter())
        .any(|i| matches!(i.op, syx_mir::MirOp::IteratorNext));
    assert!(has_iter, "for_in_array fixture must contain IteratorNext");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 6);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "for-in array sum JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected for-in native, deopt={:?} native={}",
        vm.jit_last_deopt_reason(),
        vm.jit_native_call_count()
    );
    assert_eq!(
        vm.jit_deopt_count(),
        0,
        "for-in array must not deopt, reason={:?}",
        vm.jit_last_deopt_reason()
    );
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

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_for_in_witness_natives() {
    let program = compile_prog("for_in_witness.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_iter = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| {
                matches!(
                    i.op,
                    syx_mir::MirOp::IteratorNext | syx_mir::MirOp::MakeIterator
                )
            })
    });
    assert!(has_iter, "for_in_witness fixture must contain iterator ops");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 6);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "Witness for-in sum JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected witness for-in native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_witness_natives() {
    let program = compile_prog("call_witness.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_wit = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| {
                matches!(
                    i.op,
                    syx_mir::MirOp::CallWitness(_, _)
                        | syx_mir::MirOp::CallIndirect(_)
                        | syx_mir::MirOp::OpaqueValueEq
                )
            })
    });
    assert!(
        has_wit,
        "call_witness fixture must contain CallWitness/CallIndirect/OpaqueValueEq"
    );
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "CallWitness protocol JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected CallWitness native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
    assert_eq!(
        vm.jit_deopt_count(),
        0,
        "CallWitness protocol must not deopt, reason={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_witness_multi_natives() {
    let program = compile_prog("call_witness_multi.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 41);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "multi-method protocol JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected multi-witness native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_witness_prop_natives() {
    let program = compile_prog("call_witness_prop.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "computed property JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected property native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_super_natives() {
    let program = compile_prog("call_super.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_cs = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallSuper(_)))
    });
    assert!(has_cs, "call_super fixture must contain CallSuper");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 11);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "CallSuper override JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected CallSuper native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
    assert_eq!(
        vm.jit_deopt_count(),
        0,
        "CallSuper override must not deopt, reason={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_super_init_natives() {
    let program = compile_prog("call_super_init.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_cs = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallSuper(_)))
    });
    assert!(has_cs, "call_super_init fixture must contain CallSuper");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "CallSuper init JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected CallSuper init native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_super_multi_natives() {
    let program = compile_prog("call_super_multi.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 111);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "multi-level CallSuper JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected multi CallSuper native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_value_eq_natives() {
    let program = compile_prog("value_eq.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_ve = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::ValueEq | syx_mir::MirOp::ValueNe))
    });
    assert!(has_ve, "value_eq fixture must contain ValueEq/ValueNe");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "ValueEq JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected ValueEq native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
    assert_eq!(
        vm.jit_deopt_count(),
        0,
        "ValueEq must not deopt, reason={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_value_ne_natives() {
    let program = compile_prog("value_ne.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "ValueNe JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected ValueNe native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_value_eq_str_natives() {
    let program = compile_prog("value_eq_str.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "string ValueEq JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected string ValueEq native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_bit_ops_natives() {
    let program = compile_prog("bit_ops.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_bit = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| {
                matches!(
                    i.op,
                    syx_mir::MirOp::BitAnd { .. }
                        | syx_mir::MirOp::BitOr { .. }
                        | syx_mir::MirOp::BitXor { .. }
                        | syx_mir::MirOp::Shl { .. }
                        | syx_mir::MirOp::Shr { .. }
                        | syx_mir::MirOp::BitNot { .. }
                        | syx_mir::MirOp::NumericCast { .. }
                )
            })
    });
    assert!(has_bit, "bit_ops fixture must contain bit/NumericCast ops");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "bit ops JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected bit ops native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_jump_if_nil_natives() {
    let program = compile_prog("jump_if_nil.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_jin = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::JumpIfNil(_)))
    });
    assert!(has_jin, "jump_if_nil fixture must contain JumpIfNil");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "JumpIfNil JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected JumpIfNil native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_numeric_cast_natives() {
    // Int8 += lowers to Add { kind: I8 } (wrap); truncate-after-op is the J34 nail.
    let program = compile_prog("numeric_cast.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_narrow_add = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| {
                matches!(
                    i.op,
                    syx_mir::MirOp::Add { kind: 0 } | syx_mir::MirOp::NumericCast { .. }
                )
            })
    });
    assert!(
        has_narrow_add,
        "numeric_cast fixture must contain I8 Add or NumericCast"
    );
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "Int8 wrap Add JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected Int8 wrap native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_closure_natives() {
    let program = compile_prog("call_closure.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_cl = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| {
                matches!(
                    i.op,
                    syx_mir::MirOp::MakeClosure(_, _) | syx_mir::MirOp::CallClosure(_)
                )
            })
    });
    assert!(
        has_cl,
        "call_closure fixture must contain MakeClosure/CallClosure"
    );
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "CallClosure JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected CallClosure native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
    assert_eq!(
        vm.jit_deopt_count(),
        0,
        "CallClosure must not deopt main, reason={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_closure_capture_natives() {
    let program = compile_prog("call_closure_capture.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "CallClosure capture JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected capture closure native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_call_closure_hof_natives() {
    let program = compile_prog("call_closure_hof.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "HOF CallClosure JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected HOF native path, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_callindirect_vtable_natives() {
    let program = compile_prog("callindirect_vtable.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    let has_ci = main
        .blocks
        .iter()
        .flat_map(|b| b.instructions.iter())
        .chain(main.instructions.iter())
        .any(|i| matches!(i.op, syx_mir::MirOp::CallIndirect(_)));
    assert!(
        has_ci,
        "callindirect_vtable fixture must contain CallIndirect"
    );
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "CallIndirect vtable JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected main or callee native, deopt={:?} native={}",
        vm.jit_last_deopt_reason(),
        vm.jit_native_call_count()
    );
    assert_eq!(
        vm.jit_deopt_count(),
        0,
        "CallIndirect vtable must not deopt, reason={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_greeter_hello_natives() {
    let program = compile_prog("greeter_hello.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_eq!(interp.as_str(), "Greeter");
    assert_eq!(
        jit.as_str(),
        "Greeter",
        "ObjectGet via VM heap must not return empty/0"
    );
    let get_ready = program.functions.iter().any(|f| {
        f.name.contains("getName")
            && (vm.jit_native_ready(&f.name) || vm.jit_native_call_count() >= 1)
    });
    assert!(
        get_ready || vm.jit_native_call_count() >= 1,
        "expected getName native via heap bridge, deopt={:?} native={}",
        vm.jit_last_deopt_reason(),
        vm.jit_native_call_count()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_dictbuild_natives() {
    let program = compile_prog("dictbuild_deopt.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    let interp_n = Value::materialize_dict(interp.clone())
        .map(|d| d.len())
        .unwrap_or(0);
    let jit_n = Value::materialize_dict(jit.clone())
        .map(|d| d.len())
        .unwrap_or(0);
    assert!(interp_n >= 1, "interp dict entries={interp_n}");
    assert_eq!(interp_n, jit_n, "DictBuild native must match interpreter");
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected DictBuild native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_callhost_joined_natives() {
    let program = compile_prog("callhost_joined.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_host = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
    });
    assert!(has_host, "joined fixture must contain CallHost");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "joined CallHost Value JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected joined native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_arr_sorted_natives() {
    let program = compile_prog("arr_sorted.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_sorted = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::ArrSorted))
    });
    assert!(has_sorted, "arr_sorted fixture must contain ArrSorted");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 1);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "ArrSorted JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected ArrSorted native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_dictbuild8_natives() {
    let program = compile_prog("dictbuild8.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_dict5 = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::DictBuild(n) if n >= 5))
    });
    assert!(has_dict5, "dictbuild8 fixture must contain DictBuild(n≥5)");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 5);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "DictBuild≤8 JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected DictBuild≤8 native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_arraybuild16_natives() {
    let program = compile_prog("arraybuild16.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_arr12 = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::ArrayBuild(n) if n >= 9))
    });
    assert!(
        has_arr12,
        "arraybuild16 fixture must contain ArrayBuild(n≥9)"
    );
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 12);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "ArrayBuild≤16 JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected ArrayBuild≤16 native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_dictbuild16_natives() {
    let program = compile_prog("dictbuild16.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_dict9 = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::DictBuild(n) if n >= 9))
    });
    assert!(has_dict9, "dictbuild16 fixture must contain DictBuild(n≥9)");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 12);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "DictBuild≤16 JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected DictBuild≤16 native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_ref_eq_natives() {
    let program = compile_prog("ref_eq.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_ref = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::RefEq | syx_mir::MirOp::RefNe))
    });
    assert!(has_ref, "ref_eq fixture must contain RefEq/RefNe");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "RefEq JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected RefEq native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_array_map_hof_natives() {
    let program = compile_prog("array_map.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_host = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
    });
    assert!(has_host, "array_map fixture must contain CallHost");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 8);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "array.map HOF JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected array.map native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_array_filter_hof_natives() {
    let program = compile_prog("array_filter.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_host = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
    });
    assert!(has_host, "array_filter fixture must contain CallHost");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 2);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "array.filter HOF JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected array.filter native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_array_reduce_hof_natives() {
    let program = compile_prog("array_reduce.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_host = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
    });
    assert!(has_host, "array_reduce fixture must contain CallHost");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 10);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "array.reduce HOF JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected array.reduce native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_if_expr_after_elseif_natives() {
    let program = compile_prog("if_expr_after_elseif.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "if-expr after else-if JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected if-expr native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_array_flat_map_hof_natives() {
    let program = compile_prog("array_flat_map.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_host = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
    });
    assert!(has_host, "array_flat_map fixture must contain CallHost");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 3);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "array.flatMap HOF JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected array.flatMap native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_random_next_int_natives() {
    let program = compile_prog("random_next_int.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_host = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
    });
    assert!(has_host, "random_next_int fixture must contain CallHost");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "Random.nextInt JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected Random.nextInt native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_random_in_range_natives() {
    let program = compile_prog("random_in_range.sy");
    let mir = program.mir_module.as_ref().expect("mir_module");
    let has_host = mir.functions.iter().any(|f| {
        f.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .chain(f.instructions.iter())
            .any(|i| matches!(i.op, syx_mir::MirOp::CallHost(_)))
    });
    assert!(has_host, "random_in_range fixture must contain CallHost");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "Int.random(in:) JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected Int.random native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_time_now_ms_natives() {
    let program = compile_prog("time_now_ms.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "Time.nowMs JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected Time.nowMs native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_path_join_natives() {
    let program = compile_prog("path_join.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "FilePath.join JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected FilePath.join native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_path_exists_bool_natives() {
    let program = compile_prog("path_exists_bool.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "FilePath.exists == false JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected FilePath.exists native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_path_join_exists_bool_natives() {
    let program = compile_prog("path_join_exists_bool.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "join then exists == false JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected path join+exists native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_scope_exit_deinit_natives() {
    let program = compile_prog("scope_exit_deinit.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "scope-exit deinit count JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected scope-exit deinit native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_env_get_natives() {
    let program = compile_prog("env_get.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "Process.env JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected Process.env native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}

#[test]
#[ignore = "JIT Suite differential; run via CI jit job with --include-ignored"]
fn jit_file_exists_natives() {
    let program = compile_prog("file_exists.sy");
    let interp = run_interp(&program, "main", &[]);
    let (jit, vm) = run_jit(&program, "main", &[]);
    assert_i32(&interp, 42);
    assert_eq!(
        interp.as_i32(),
        jit.as_i32(),
        "File.exists JIT must match interpreter"
    );
    assert!(
        vm.jit_native_call_count() >= 1 || vm.jit_native_ready("main"),
        "expected File.exists native, deopt={:?}",
        vm.jit_last_deopt_reason()
    );
}
