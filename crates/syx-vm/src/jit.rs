use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};

use syx_codegen::CompiledProgram;
use syx_diagnostics::{Span, SyxDiagnostic, SyxResult};

use crate::host_permission::check_runtime_host_permission;
use crate::vm_error_at;
use syx_runtime_core::Value;

/// Permission denial from JIT CallHost bridge → surfaced by `invoke_native`.
thread_local! {
    static JIT_HOST_PERM_ERR: RefCell<Option<SyxDiagnostic>> = const { RefCell::new(None) };
}

fn take_jit_host_perm_err() -> Option<SyxDiagnostic> {
    JIT_HOST_PERM_ERR.with(|c| c.borrow_mut().take())
}

fn set_jit_host_perm_err(err: SyxDiagnostic) {
    JIT_HOST_PERM_ERR.with(|c| *c.borrow_mut() = Some(err));
}

/// CallIndirect / CallSuper / CallClosure must surface S024 like CallHost.
/// Other interpret errors stay fail-closed as Nil (Witness IteratorNext).
#[cfg(feature = "jit-tier2")]
fn jit_bridge_surface_err(err: SyxDiagnostic) -> i32 {
    if err.code.as_deref() == Some("S024") {
        set_jit_host_perm_err(err);
        syx_cranelift_jit::set_jit_host_abort(true);
    } else if err.code.as_deref() == Some("R003") {
        syx_cranelift_jit::set_jit_narrow_err(err);
    }
    syx_cranelift_jit::NIL_TAG
}

#[cfg(feature = "jit-tier2")]
fn take_native_runtime_err() -> Option<SyxDiagnostic> {
    if let Some(err) = take_jit_host_perm_err() {
        return Some(err);
    }
    syx_cranelift_jit::take_jit_narrow_err()
}

#[cfg(feature = "jit-tier2")]
fn jit_try_native(vm: &mut crate::WasmVM, name: &str, args: &[Value]) -> Option<i32> {
    match vm.jit.invoke_native(name, args) {
        Ok(Some(val)) => Some(value_to_jit_i32(&val)),
        Ok(None) => None,
        Err(err) if err.code.as_deref() == Some("S024") => Some(jit_bridge_surface_err(err)),
        Err(err) if err.code.as_deref() == Some("R003") => Some(jit_bridge_surface_err(err)),
        Err(_) => None,
    }
}

// S3-I66: process-local JIT env gate cache (unset=0, false=1, true=2).
// Hot Call path must not pay `env::var` every recursion. Unset `SYX_JIT_TIER2` is on.
const JIT_ENV_UNSET: u8 = 0;
const JIT_ENV_FALSE: u8 = 1;
const JIT_ENV_TRUE: u8 = 2;

static JIT_FASTPATH_GATE: AtomicU8 = AtomicU8::new(JIT_ENV_UNSET);
static JIT_TIER2_GATE: AtomicU8 = AtomicU8::new(JIT_ENV_UNSET);

/// Clear cached `SYX_JIT_FASTPATH` / `SYX_JIT_TIER2` gates.
/// Call after `syx_config::install_runtime_config` so `--jit` / `--no-jit` take effect,
/// and from tests that mutate env.
pub fn reset_jit_env_gates() {
    JIT_FASTPATH_GATE.store(JIT_ENV_UNSET, Ordering::Relaxed);
    JIT_TIER2_GATE.store(JIT_ENV_UNSET, Ordering::Relaxed);
}

/// J4/J5/J9/J17/J21/J25/J29/J33: install CallHost + heap + dispatch + ValueEq bridges.
#[cfg(feature = "jit-tier2")]
pub fn ensure_jit_host_bridge() {
    if !syx_cranelift_jit::host_bridge_installed() {
        syx_cranelift_jit::register_host_bridge(jit_int_host_bridge);
    }
    if !syx_cranelift_jit::call_indirect_bridge_installed() {
        syx_cranelift_jit::register_call_indirect_bridge(jit_call_indirect_bridge);
    }
    if !syx_cranelift_jit::call_witness_bridge_installed() {
        // Same invoke path as CallIndirect (method index → fn table).
        syx_cranelift_jit::register_call_witness_bridge(jit_call_indirect_bridge);
    }
    if !syx_cranelift_jit::call_super_bridge_installed() {
        syx_cranelift_jit::register_call_super_bridge(jit_call_super_bridge);
    }
    if !syx_cranelift_jit::value_eq_bridge_installed() {
        syx_cranelift_jit::register_value_eq_bridge(jit_value_eq_bridge);
    }
    if !syx_cranelift_jit::ref_eq_bridge_installed() {
        syx_cranelift_jit::register_ref_eq_bridge(jit_ref_eq_bridge);
    }
    if !syx_cranelift_jit::arr_sorted_bridge_installed() {
        syx_cranelift_jit::register_arr_sorted_bridge(jit_arr_sorted_bridge);
    }
    if !syx_cranelift_jit::arr_sorted_by_bridge_installed() {
        syx_cranelift_jit::register_arr_sorted_by_bridge(jit_arr_sorted_by_bridge);
    }
    if !syx_cranelift_jit::make_closure_bridge_installed() {
        syx_cranelift_jit::register_make_closure_bridge(jit_make_closure_bridge);
    }
    if !syx_cranelift_jit::call_closure_bridge_installed() {
        syx_cranelift_jit::register_call_closure_bridge(jit_call_closure_bridge);
    }
    if !syx_cranelift_jit::store_global_bridge_installed() {
        syx_cranelift_jit::register_store_global_bridge(jit_store_global_bridge);
    }
    crate::jit_heap::ensure_jit_heap_bridge();
}

/// J48: publish thin-ABI StoreGlobal into the active VM globals table.
#[cfg(feature = "jit-tier2")]
fn jit_store_global_bridge(slot: usize, value: i32) {
    use crate::program_ctx::with_active_vm;
    let _ = with_active_vm(|vm| {
        if vm.globals.len() <= slot {
            vm.globals.resize(slot + 1, Value::Nil);
        }
        if syx_cranelift_jit::is_bool_handle(value) {
            vm.globals[slot] = Value::Bool(value & 1 != 0);
        } else if syx_cranelift_jit::is_tagged_handle(value) {
            vm.globals[slot] = jit_i32_to_value(value);
        } else {
            match &vm.globals[slot] {
                Value::Bool(_) => vm.globals[slot] = Value::Bool(value != 0),
                Value::Str(_) if value == 0 => {}
                _ => vm.globals[slot] = Value::I32(value),
            }
        }
    });
}

/// J17: CallIndirect — resolve fn_idx via program_ctx + active VM (native or interpret).
#[cfg(feature = "jit-tier2")]
fn jit_call_indirect_bridge(fn_idx: u32, argc: u32, args: &[i32]) -> i32 {
    use crate::program_ctx::{with_active_vm, with_program_ctx};

    // Fail closed as Nil (not plain 0) so Witness IteratorNext does not spin.
    let nil = syx_cranelift_jit::NIL_TAG;
    let Some(ctx) = with_program_ctx(|c| c.clone()) else {
        return nil;
    };
    let Some(func) = ctx.program.functions.get(fn_idx as usize) else {
        return nil;
    };
    let take = (argc as usize).min(args.len());
    let mut owned: Vec<Value> = args[..take].iter().copied().map(jit_i32_to_value).collect();
    let is_ctor = func.name.ends_with("_init") || func.name.ends_with("_deinit");
    if func.name.ends_with("_deinit") {
        if let Some(recv) = owned.first() {
            Value::mark_object_weak_dead(recv);
        }
    }
    if !is_ctor {
        if let Some(recv) = owned.first_mut() {
            *recv = crate::service_hosts::materialize_lazy_receiver(recv.clone())
                .unwrap_or_else(|_| recv.clone());
        }
    }
    // Prefer active VM (host→user / nested CallIndirect reentrancy pattern).
    // Try native entry first (J17), then interpret.
    if let Some(v) = with_active_vm(|vm| {
        let resolved = vm.resolve_virtual_method(func, &owned, &ctx.program);
        let name = resolved.name.as_str();
        let _ = vm.jit.maybe_compile(name, &ctx.program);
        if let Some(v) = jit_try_native(vm, name, &owned) {
            return v;
        }
        match vm.run_function_with_owned_args(resolved, &ctx.program, owned.clone()) {
            Ok(val) => value_to_jit_i32(&val),
            Err(err) => jit_bridge_surface_err(err),
        }
    }) {
        return v;
    }
    let mut vm = crate::WasmVM::default();
    vm.runtime = ctx.runtime.clone();
    match vm.run_function_with_owned_args(func, &ctx.program, owned) {
        Ok(val) => value_to_jit_i32(&val),
        Err(err) => jit_bridge_surface_err(err),
    }
}

/// J33: ValueEq — `value_equals` on resolved JIT handles (bool as 0/1).
#[cfg(feature = "jit-tier2")]
fn jit_value_eq_bridge(left: i32, right: i32) -> i32 {
    use syx_runtime_core::value_equals;
    let a = jit_i32_to_value(left);
    let b = jit_i32_to_value(right);
    i32::from(value_equals(&a, &b))
}

/// J39: RefEq — `value_identical` on resolved JIT handles (bool as 0/1).
#[cfg(feature = "jit-tier2")]
fn jit_ref_eq_bridge(left: i32, right: i32) -> i32 {
    use syx_runtime_core::value_identical;
    // String literals live in the JIT string table. Resolving them to `Value::Str`
    // drops allocation identity, so compare the live handles first.
    let left_str = left > 0 && syx_cranelift_jit::resolve_str_handle_pub(left).is_some();
    let right_str = right > 0 && syx_cranelift_jit::resolve_str_handle_pub(right).is_some();
    if left_str && right_str {
        return i32::from(left == right);
    }
    let a = jit_i32_to_value(left);
    let b = jit_i32_to_value(right);
    i32::from(value_identical(&a, &b))
}

/// J37: ArrSorted — default `value_compare` sort (no closure).
/// Returns ARR_TAG so subsequent `ArrayGet` on the thin ABI keeps working.
#[cfg(feature = "jit-tier2")]
fn jit_arr_sorted_bridge(arr: i32) -> i32 {
    use syx_stdlib::MethodId;
    let recv = jit_i32_to_value(arr);
    let sorted = crate::hosts::call_array_method_for_mir(MethodId::ArrSorted, &recv, &[]);
    let resolved = Value::resolve_heap_slot(&sorted);
    match resolved {
        Value::Array(elems) => {
            let handles: Vec<i32> = elems.iter().map(value_to_jit_i32).collect();
            syx_cranelift_jit::intern_array_handle(handles)
        }
        other => value_to_jit_i32(&other),
    }
}

/// `sorted(by:)` — Swift `areInIncreasingOrder` (Bool true keeps order).
#[cfg(feature = "jit-tier2")]
fn jit_arr_sorted_by_bridge(arr: i32, closure: i32) -> i32 {
    use crate::program_ctx::{with_active_vm, with_program_ctx};
    let cmp = jit_i32_to_value(closure);
    let Value::Closure { fn_index, captures } = cmp else {
        return jit_arr_sorted_bridge(arr);
    };
    let Some(ctx) = with_program_ctx(|c| c.clone()) else {
        return jit_arr_sorted_bridge(arr);
    };
    let Some(func) = ctx.program.functions.get(fn_index as usize).cloned() else {
        return jit_arr_sorted_bridge(arr);
    };
    let recv = Value::resolve_heap_slot(&jit_i32_to_value(arr));
    let Value::Array(mut items) = recv else {
        return arr;
    };
    let sorted = with_active_vm(|vm| {
        let len = items.len();
        for i in 0..len {
            for j in (i + 1)..len {
                let ord = vm.run_closure_with_captures(
                    &func,
                    &ctx.program,
                    &captures,
                    vec![items[i].clone(), items[j].clone()],
                );
                let should_swap = match ord {
                    Ok(Value::I32(n)) => n > 0,
                    Ok(Value::I64(n)) => n > 0,
                    Ok(Value::Bool(b)) => !b,
                    _ => false,
                };
                if should_swap {
                    items.swap(i, j);
                }
            }
        }
        crate::jit_heap::intern_array_as_arr_tag(&Value::Array(items))
    });
    sorted.unwrap_or(arr)
}

/// J29: CallSuper — static super call; `_init`+`init_body_pc` → `run_init_on_existing_self`.
/// No virtual dispatch (unlike CallIndirect).
#[cfg(feature = "jit-tier2")]
fn jit_call_super_bridge(fn_idx: u32, argc: u32, args: &[i32]) -> i32 {
    use crate::program_ctx::{with_active_vm, with_program_ctx};

    let nil = syx_cranelift_jit::NIL_TAG;
    let Some(ctx) = with_program_ctx(|c| c.clone()) else {
        return nil;
    };
    let Some(func) = ctx.program.functions.get(fn_idx as usize) else {
        return nil;
    };
    let take = (argc as usize).min(args.len());
    let owned: Vec<Value> = args[..take].iter().copied().map(jit_i32_to_value).collect();

    let run = |vm: &mut crate::WasmVM, owned: Vec<Value>| -> i32 {
        // Align with Instruction::CallSuper: adopt subclass self for init body.
        if func.name.ends_with("_init") && func.init_body_pc > 0 {
            let param_count = func.param_count as usize;
            if owned.len() > param_count {
                let self_val = owned[0].clone();
                let init_args = owned[1..=param_count].to_vec();
                return match vm.run_init_on_existing_self(func, &ctx.program, self_val, init_args) {
                    Ok(val) => value_to_jit_i32(&val),
                    Err(err) => jit_bridge_surface_err(err),
                };
            }
        }
        // Prefer native for non-init super methods; never virtualize.
        let name = func.name.as_str();
        let _ = vm.jit.maybe_compile(name, &ctx.program);
        if let Some(v) = jit_try_native(vm, name, &owned) {
            return v;
        }
        match vm.run_function_with_owned_args(func, &ctx.program, owned) {
            Ok(val) => value_to_jit_i32(&val),
            Err(err) => jit_bridge_surface_err(err),
        }
    };

    if let Some(v) = with_active_vm(|vm| run(vm, owned.clone())) {
        return v;
    }
    let mut vm = crate::WasmVM::default();
    vm.runtime = ctx.runtime.clone();
    run(&mut vm, owned)
}

/// J21: MakeClosure — intern `Value::Closure { fn_index, captures }`.
#[cfg(feature = "jit-tier2")]
fn jit_make_closure_bridge(fn_idx: u32, cap_count: u32, captures: &[i32]) -> i32 {
    let take = (cap_count as usize).min(captures.len());
    let caps: Vec<Value> = captures[..take]
        .iter()
        .copied()
        .map(jit_i32_to_value)
        .collect();
    value_to_jit_i32(&Value::Closure {
        fn_index: fn_idx,
        captures: caps,
    })
}

/// J21: CallClosure — run via active VM `run_closure_with_captures` (captures-safe).
#[cfg(feature = "jit-tier2")]
fn jit_call_closure_bridge(closure_h: i32, argc: u32, args: &[i32]) -> i32 {
    use crate::program_ctx::{with_active_vm, with_program_ctx};

    let nil = syx_cranelift_jit::NIL_TAG;
    let closure = jit_i32_to_value(closure_h);
    let Value::Closure { fn_index, captures } = closure else {
        return nil;
    };
    let Some(ctx) = with_program_ctx(|c| c.clone()) else {
        return nil;
    };
    let Some(func) = ctx.program.functions.get(fn_index as usize) else {
        return nil;
    };
    let available = (argc as usize).min(args.len());
    // Prefer formal param_count; take the *last* N args so leftover stack
    // values below the call frame do not shift the argument window.
    let want = (func.param_count as usize).min(available);
    let start = available.saturating_sub(want);
    let owned: Vec<Value> = args[start..available]
        .iter()
        .copied()
        .map(jit_i32_to_value)
        .collect();
    if let Some(v) = with_active_vm(|vm| {
        // Empty-capture closures may run native; otherwise interpret with captures.
        if captures.is_empty() {
            let name = func.name.as_str();
            let _ = vm.jit.maybe_compile(name, &ctx.program);
            if let Some(v) = jit_try_native(vm, name, &owned) {
                return v;
            }
        }
        match vm.run_closure_with_captures(func, &ctx.program, &captures, owned.clone()) {
            Ok(val) => value_to_jit_i32(&val),
            Err(err) => jit_bridge_surface_err(err),
        }
    }) {
        return v;
    }
    let mut vm = crate::WasmVM::default();
    vm.runtime = ctx.runtime.clone();
    match vm.run_closure_with_captures(func, &ctx.program, &captures, owned) {
        Ok(val) => value_to_jit_i32(&val),
        Err(err) => jit_bridge_surface_err(err),
    }
}

/// J4/J5/J37: CallHost trampoline — resolve heap args, intern Value results.
#[cfg(feature = "jit-tier2")]
fn jit_int_host_bridge(host_id: u32, args: &[i32]) -> i32 {
    use syx_stdlib::{host_fn_index_by_name, host_fn_name_for_index, HostFnId};

    let name = syx_cranelift_jit::host_name_for_bridge(host_id)
        .or_else(|| host_fn_name_for_index(host_id).map(|s| s.to_string()))
        .unwrap_or_default();
    if name.is_empty() {
        return args.first().copied().unwrap_or(0);
    }
    if syx_cranelift_jit::jit_host_aborted() {
        return syx_cranelift_jit::NIL_TAG;
    }
    // Same permission gate as interpreter CallHost (no JIT bypass).
    if let Err(err) = check_runtime_host_permission(&name) {
        let reason = format!("S024:CallHost_denied:{name}");
        syx_cranelift_jit::record_deopt_reason(&reason);
        set_jit_host_perm_err(err);
        syx_cranelift_jit::set_jit_host_abort(true);
        return syx_cranelift_jit::NIL_TAG;
    }
    if matches!(name.as_str(), "__syx_time_now_ms" | "__syx_instant_now_ms") {
        use std::time::{SystemTime, UNIX_EPOCH};
        return SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| (d.as_millis() % (1u128 << 30)) as i32)
            .unwrap_or(0);
    }
    let mut stack: Vec<Value> = args.iter().copied().map(jit_i32_to_value).collect();
    // Numeric hosts (Math.min → __syx_int_min) live past HostFnId::all().
    if let Ok(true) = crate::hosts::dispatch_numeric_host(&name, &mut stack) {
        return value_to_jit_i32(&stack.pop().unwrap_or(Value::Nil));
    }
    // J37/J41: collection hosts (joined/reverse/dict/set + array HOF map/filter/reduce).
    // ADR-225: HOF Err → NIL_TAG + observable reason; never silent `[]` success.
    match crate::hosts::dispatch_collection_host(&name, &mut stack) {
        Ok(true) => {
            let v = stack.pop().unwrap_or(Value::Nil);
            // J41: HOF/transform Arrays that feed `ArrayGet` need ARR_TAG.
            // Keep Process.args / other HostFn Arrays as VAL_TAG (argv filtering).
            if matches!(v, Value::Array(_))
                && matches!(
                    name.as_str(),
                    "__syx_array_map"
                        | "__syx_array_filter"
                        | "__syx_array_flat_map"
                        | "__syx_array_reverse"
                        | "__syx_array_sorted"
                )
            {
                return crate::jit_heap::intern_array_as_arr_tag(&v);
            }
            return value_to_jit_i32(&v);
        }
        Err(e) => {
            let reason = format!("CallHost_err:{name}:{}", e.message);
            syx_cranelift_jit::record_deopt_reason(&reason);
            return syx_cranelift_jit::NIL_TAG;
        }
        Ok(false) => {}
    }
    // Result hosts are not HostFnId entries. Without this, the bridge returns
    // `args[0]` — the payload ("x") for isOk, or a pad 0 when arity was wrong.
    match crate::hosts::dispatch_result_host(&name, &mut stack) {
        Ok(true) => {
            let v = stack.pop().unwrap_or(Value::Nil);
            return value_to_jit_i32(&v);
        }
        Err(e) => {
            let reason = format!("CallHost_err:{name}:{}", e.message);
            syx_cranelift_jit::record_deopt_reason(&reason);
            return syx_cranelift_jit::NIL_TAG;
        }
        Ok(false) => {}
    }
    let Some(abs) = host_fn_index_by_name(&name) else {
        return args.first().copied().unwrap_or(0);
    };
    let Some(id) = HostFnId::all().get(abs as usize).copied() else {
        return args.first().copied().unwrap_or(0);
    };
    if let Some(host) = crate::hosts::host_fn_for(id) {
        let _ = host(&mut stack);
    }
    value_to_jit_i32(&stack.pop().unwrap_or(Value::Nil))
}

#[cfg(not(feature = "jit-tier2"))]
pub fn ensure_jit_host_bridge() {}

/// J9: map VM `Value` → Cranelift i32 via live handle table (not shallow field copy).
#[cfg(feature = "jit-tier2")]
pub(crate) fn value_to_jit_i32(v: &Value) -> i32 {
    crate::jit_heap::intern_jit_value(v.clone())
}

#[cfg(feature = "jit-tier2")]
fn jit_i32_to_value(n: i32) -> Value {
    crate::jit_heap::resolve_jit_value(n)
}

/// J47: round-trip JIT trampoline globals into the VM table after native invoke.
/// String/Bool/tagged handles written by `StoreGlobal` must survive the next call's
/// `set_scalar_globals` sync (previously only I32/Nil were written back).
#[cfg(feature = "jit-tier2")]
pub fn write_back_jit_globals(globals: &mut Vec<Value>) {
    let snap = syx_cranelift_jit::snapshot_scalar_globals();
    for (i, slot) in snap.into_iter().enumerate() {
        if globals.len() <= i {
            globals.resize(i + 1, Value::Nil);
        }
        if syx_cranelift_jit::is_bool_handle(slot) {
            globals[i] = Value::Bool(slot & 1 != 0);
            continue;
        }
        if syx_cranelift_jit::is_tagged_handle(slot) {
            globals[i] = jit_i32_to_value(slot);
            continue;
        }
        match &globals[i] {
            Value::I32(_) | Value::I64(_) | Value::Nil => {
                globals[i] = Value::I32(slot);
            }
            Value::Bool(_) => {
                globals[i] = Value::Bool(slot != 0);
            }
            Value::Str(_) => {
                // Untagged 0 after a cleared table — keep prior Str rather than I32(0).
                if slot != 0 {
                    globals[i] = jit_i32_to_value(slot);
                }
            }
            // J48: platform Int may land as other numeric variants; still write back.
            other if syx_runtime_core::value_kind(other).is_some() => {
                globals[i] = Value::I32(slot);
            }
            _ => {
                // J48: never drop a non-zero StoreGlobal for an unknown global shape.
                if slot != 0 {
                    globals[i] = Value::I32(slot);
                }
            }
        }
    }
}

#[cfg(not(feature = "jit-tier2"))]
pub fn write_back_jit_globals(_globals: &mut Vec<Value>) {}

#[cfg(test)]
pub fn reset_jit_env_gates_for_test() {
    reset_jit_env_gates();
}

fn env_flag_true(name: &str) -> bool {
    std::env::var(name)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn load_or_init_gate(slot: &AtomicU8, compute: impl FnOnce() -> bool) -> bool {
    match slot.load(Ordering::Relaxed) {
        JIT_ENV_FALSE => false,
        JIT_ENV_TRUE => true,
        _ => {
            let v = compute();
            slot.store(
                if v { JIT_ENV_TRUE } else { JIT_ENV_FALSE },
                Ordering::Relaxed,
            );
            v
        }
    }
}

/// Ladder 36 / ADR-140: tier-2 native entry metadata.
#[derive(Debug, Clone)]
pub struct JitNativeMeta {
    pub code_len: usize,
    pub deopt_version: u32,
    pub native: bool,
    pub code_ptr: usize,
    pub param_count: u32,
}

/// JIT compiler with hot-path counter and optional Cranelift tier-2.
///
/// **ADR-140 / J0–J3:** Cranelift lowers Suite MirOps and the VM **invokes** the native entry.
/// Default on (0.6.1 / M18); disable with `SYX_JIT_TIER2=0` / `--no-jit`.
/// Force on with `SYX_JIT_TIER2=1` / `syx --jit`. Unsupported ops → deopt + reason.
#[derive(Debug, Clone)]
pub struct JitCompiler {
    hot_threshold: u32,
    counters: HashMap<String, u32>,
    compiled: HashMap<String, Vec<u8>>,
    native_meta: HashMap<String, JitNativeMeta>,
    deopt_funcs: HashMap<String, u32>,
    deopt_count: u64,
    native_call_count: u64,
    last_deopt_reason: Option<String>,
}

impl Default for JitCompiler {
    fn default() -> Self {
        let threshold = if Self::fastpath_enabled() || Self::tier2_opt_in_enabled() {
            1
        } else {
            1000
        };
        Self::new(threshold)
    }
}

impl JitCompiler {
    pub fn new(hot_threshold: u32) -> Self {
        Self {
            hot_threshold,
            counters: HashMap::new(),
            compiled: HashMap::new(),
            native_meta: HashMap::new(),
            deopt_funcs: HashMap::new(),
            deopt_count: 0,
            native_call_count: 0,
            last_deopt_reason: None,
        }
    }

    /// S3-I66: cached `SYX_JIT_FASTPATH` (default off).
    pub fn fastpath_enabled() -> bool {
        load_or_init_gate(&JIT_FASTPATH_GATE, || env_flag_true("SYX_JIT_FASTPATH"))
    }

    pub fn record_call(&mut self, func: &str) {
        *self.counters.entry(func.to_string()).or_insert(0) += 1;
    }

    pub fn call_count(&self, func: &str) -> u32 {
        self.counters.get(func).copied().unwrap_or(0)
    }

    pub fn should_jit(&self, func: &str) -> bool {
        self.call_count(func) >= self.effective_hot_threshold()
    }

    pub fn deopt_count(&self) -> u64 {
        self.deopt_count
    }

    pub fn native_call_count(&self) -> u64 {
        self.native_call_count
    }

    pub fn last_deopt_reason(&self) -> Option<&str> {
        self.last_deopt_reason.as_deref()
    }

    pub fn maybe_compile(&mut self, func: &str, program: &CompiledProgram) -> Option<&[u8]> {
        self.record_call(func);
        if !self.should_jit(func) {
            return None;
        }
        if self.deopt_funcs.contains_key(func) {
            return self.compiled.get(func).map(|b| b.as_slice());
        }
        if !self.compiled.contains_key(func) {
            #[cfg(feature = "jit-tier2")]
            if Self::tier2_opt_in_enabled() {
                if let Some(mir) = program.mir_module.as_ref() {
                    ensure_jit_host_bridge();
                    syx_cranelift_jit::set_host_names(&program.host_fn_names);
                    let fn_table: Vec<(String, u32)> = program
                        .functions
                        .iter()
                        .enumerate()
                        .map(|(i, f)| (f.name.to_string(), i as u32))
                        .collect();
                    syx_cranelift_jit::set_fn_index_table(&fn_table);
                    match syx_cranelift_jit::compile_hot_function(mir, func) {
                        Ok(entry) if entry.native => {
                            self.native_meta.insert(
                                func.to_string(),
                                JitNativeMeta {
                                    code_len: entry.code_len,
                                    deopt_version: entry.deopt_version,
                                    native: true,
                                    code_ptr: entry.code_ptr,
                                    param_count: entry.param_count,
                                },
                            );
                            self.compiled.insert(
                                func.to_string(),
                                format!("cranelift-jit-native:{func}:{}", entry.code_len)
                                    .into_bytes(),
                            );
                        }
                        Ok(_) => {}
                        Err(e) => {
                            let reason = e.to_string();
                            self.deopt_with_reason(func, &reason);
                        }
                    }
                }
            }
            if Self::fastpath_enabled() && !self.compiled.contains_key(func) {
                if let Some(mir_fn) = program.mir_functions.get(func) {
                    if mir_fn.instructions.len() >= 4 {
                        self.compiled.insert(
                            func.to_string(),
                            format!("mir-fastpath:{func}").into_bytes(),
                        );
                    }
                }
            }
            if !self.compiled.contains_key(func) {
                let stub = format!("jit-stub:{func}:{}", program.functions.len()).into_bytes();
                self.compiled.insert(func.to_string(), stub);
            }
        }
        self.compiled.get(func).map(|b| b.as_slice())
    }

    pub fn fastpath_ready(&self, func: &str) -> bool {
        self.compiled
            .get(func)
            .map(|b| b.starts_with(b"mir-fastpath:") || b.starts_with(b"cranelift-jit-native:"))
            .unwrap_or(false)
    }

    pub fn native_ready(&self, func: &str) -> bool {
        self.native_meta
            .get(func)
            .map(|m| m.native && m.code_ptr != 0 && !self.deopt_funcs.contains_key(func))
            .unwrap_or(false)
    }

    pub fn native_meta(&self, func: &str) -> Option<&JitNativeMeta> {
        self.native_meta.get(func)
    }

    /// Invoke Cranelift native entry; materializes i32 / tagged-string results.
    #[cfg(feature = "jit-tier2")]
    pub fn invoke_native(&mut self, func: &str, args: &[Value]) -> SyxResult<Option<Value>> {
        self.invoke_native_with_globals(func, args, None)
    }

    /// Like `invoke_native`, optionally syncing VM scalar globals through trampolines.
    #[cfg(feature = "jit-tier2")]
    pub fn invoke_native_with_globals(
        &mut self,
        func: &str,
        args: &[Value],
        globals: Option<&mut Vec<Value>>,
    ) -> SyxResult<Option<Value>> {
        if !self.native_ready(func) {
            return Ok(None);
        }
        let meta = self.native_meta.get(func).cloned().ok_or_else(|| {
            vm_error_at(
                format!("JIT: missing meta for {func}"),
                None,
                Span::DUMMY,
                "R003",
            )
        })?;
        if let Some(g) = globals.as_ref() {
            let ints: Vec<i32> = g.iter().map(value_to_jit_i32).collect();
            syx_cranelift_jit::set_scalar_globals(&ints);
        }
        let iargs: Vec<i32> = args.iter().map(value_to_jit_i32).collect();
        let entry = syx_cranelift_jit::JitNativeEntry {
            func_name: func.to_string(),
            code_len: meta.code_len,
            deopt_version: meta.deopt_version,
            native: true,
            code_ptr: meta.code_ptr,
            param_count: meta.param_count,
        };
        // Nested CallClosure must not wipe a pending R003 from the caller.
        if !syx_cranelift_jit::jit_host_aborted() {
            let _ = take_jit_host_perm_err();
            let _ = syx_cranelift_jit::take_jit_narrow_err();
            syx_cranelift_jit::set_jit_host_abort(false);
        }
        match syx_cranelift_jit::invoke_native(&entry, &iargs) {
            Ok(n) => {
                if let Some(err) = take_native_runtime_err() {
                    if err.code.as_deref() == Some("S024") {
                        self.deopt_with_reason(func, "S024:CallHost_denied");
                    }
                    return Err(err);
                }
                self.native_call_count += 1;
                if let Some(g) = globals {
                    write_back_jit_globals(g);
                }
                Ok(Some(jit_i32_to_value(n)))
            }
            Err(e) => {
                if let Some(err) = take_native_runtime_err() {
                    if err.code.as_deref() == Some("S024") {
                        self.deopt_with_reason(func, "S024:CallHost_denied");
                    }
                    return Err(err);
                }
                if e.code.as_deref() == Some("R003") {
                    return Err(e);
                }
                let reason = e.to_string();
                self.deopt_with_reason(func, &reason);
                Ok(None)
            }
        }
    }

    #[cfg(not(feature = "jit-tier2"))]
    pub fn invoke_native(&mut self, _func: &str, _args: &[Value]) -> SyxResult<Option<Value>> {
        Ok(None)
    }

    /// Ladder 36 / ADR-140: deopt to interpreter (unsupported op / GC / await / host).
    pub fn deopt(&mut self, func: &str) {
        self.deopt_with_reason(func, "Deopt");
    }

    pub fn deopt_with_reason(&mut self, func: &str, reason: &str) {
        self.deopt_count += 1;
        self.last_deopt_reason = Some(reason.to_string());
        #[cfg(feature = "jit-tier2")]
        syx_cranelift_jit::record_deopt_reason(reason);
        self.deopt_funcs
            .insert(func.to_string(), syx_cranelift_jit_deopt_version());
        self.compiled.remove(func);
        self.native_meta.remove(func);
        #[cfg(feature = "jit-tier2")]
        {
            // A nested callee can deopt while the caller is still running native
            // code and holding live VAL_TAG handles. Clearing the heap here
            // dangles those handles (array locals print as raw tags).
            syx_cranelift_jit::invalidate_jit_cache();
        }
    }

    pub fn invalidate_all(&mut self) {
        self.compiled.clear();
        self.native_meta.clear();
        self.deopt_funcs.clear();
        #[cfg(feature = "jit-tier2")]
        {
            syx_cranelift_jit::invalidate_jit_cache();
            crate::jit_heap::clear_jit_value_heap();
        }
    }

    pub fn hotspot_count(&self) -> usize {
        self.counters
            .values()
            .filter(|c| **c >= self.hot_threshold)
            .count()
    }

    pub fn tier2_bench_enabled() -> bool {
        std::env::var("SYX_JIT_TIER2_BENCH")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    }

    pub fn tier2_nightly_default_enabled() -> bool {
        std::env::var("SYX_JIT_TIER2").is_err()
            && std::env::var("SYX_NIGHTLY")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false)
    }

    /// 0.6.1 / M18: production default is **on** (kill-switch: `SYX_JIT_TIER2=0` / `--no-jit`).
    pub fn tier2_prod_default_enabled() -> bool {
        true
    }

    /// Cached gate: explicit env wins; else live `syx_config::jit_tier2` (CLI `--jit` / default).
    pub fn tier2_opt_in_enabled() -> bool {
        load_or_init_gate(&JIT_TIER2_GATE, || match std::env::var("SYX_JIT_TIER2") {
            Ok(v) if v == "0" || v.eq_ignore_ascii_case("false") => false,
            Ok(v) if v == "1" || v.eq_ignore_ascii_case("true") => true,
            Ok(_) => false,
            // Config already folds CLI + env default via `jit_tier2_from_env` / `from_cli`.
            Err(_) => syx_config::jit_tier2_enabled(),
        })
    }

    pub fn effective_hot_threshold(&self) -> u32 {
        if Self::tier2_opt_in_enabled() {
            1
        } else {
            self.hot_threshold
        }
    }

    pub fn tier2_bench_min_ratio() -> f64 {
        if cfg!(debug_assertions) {
            0.85
        } else {
            2.0
        }
    }
}

#[cfg(feature = "jit-tier2")]
fn syx_cranelift_jit_deopt_version() -> u32 {
    syx_cranelift_jit::cranelift_jit_deopt_version()
}

#[cfg(not(feature = "jit-tier2"))]
fn syx_cranelift_jit_deopt_version() -> u32 {
    140
}

#[cfg(feature = "jit-tier2")]
pub fn cranelift_jit_tier2_prod_ready() -> bool {
    syx_cranelift_jit::cranelift_jit_tier2_prod_ready()
}

#[cfg(not(feature = "jit-tier2"))]
pub fn cranelift_jit_tier2_prod_ready() -> bool {
    false
}

pub fn run_with_jit(program: &CompiledProgram, entry: &str) -> SyxResult<()> {
    let mut jit = JitCompiler::default();
    for func in &program.functions {
        if func.name == entry {
            let _ = jit.maybe_compile(entry, program);
            break;
        }
    }
    Ok(())
}

/// Ladder 36 FQ6: global JIT cache invalidation (GC safepoint).
pub fn invalidate_all_jit_caches() {
    #[cfg(feature = "jit-tier2")]
    {
        syx_cranelift_jit::invalidate_jit_cache();
        crate::jit_heap::clear_jit_value_heap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};
    use syx_codegen::{FunctionUnit, Instruction};

    /// Process env + gate cache are global; serialize tests that mutate them.
    static JIT_ENV_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_jit_env() -> MutexGuard<'static, ()> {
        JIT_ENV_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn hot_path_counter_triggers_jit_stub() {
        let mut jit = JitCompiler::new(3);
        let program = CompiledProgram {
            functions: vec![FunctionUnit {
                name: "main".into(),
                param_count: 0,
                local_count: 0,
                instructions: vec![Instruction::Return],
                instruction_spans: vec![],
                local_names: vec![],
                local_types: vec![],
                source_name: Default::default(),
                init_body_pc: 0,
                init_wrap_pc: 0,
                has_begin_try: false,
                can_stack_bind: false,
            }],
            ..Default::default()
        };
        assert!(!jit.should_jit("main"));
        for _ in 0..3 {
            jit.record_call("main");
        }
        assert!(jit.should_jit("main"));
        assert!(jit.maybe_compile("main", &program).is_some());
    }

    #[test]
    fn fastpath_marker_when_env_enabled() {
        let _guard = lock_jit_env();
        reset_jit_env_gates_for_test();
        std::env::remove_var("SYX_JIT_TIER2");
        std::env::set_var("SYX_JIT_FASTPATH", "1");
        reset_jit_env_gates_for_test();
        let mut jit = JitCompiler::new(2);
        let mut program = CompiledProgram {
            functions: vec![FunctionUnit {
                name: "hot".into(),
                param_count: 0,
                local_count: 0,
                instructions: vec![Instruction::Return],
                instruction_spans: vec![],
                local_names: vec![],
                local_types: vec![],
                source_name: Default::default(),
                init_body_pc: 0,
                init_wrap_pc: 0,
                has_begin_try: false,
                can_stack_bind: false,
            }],
            ..Default::default()
        };
        program.mir_functions.insert(
            smol_str::SmolStr::new("hot"),
            syx_mir::MirFunction {
                name: "hot".into(),
                param_count: 0,
                local_count: 0,
                entry: 0,
                blocks: vec![],
                instructions: vec![
                    syx_mir::MirInstr {
                        dest: None,
                        op: syx_mir::MirOp::Return,
                        span: None,
                    };
                    4
                ],
                local_names: vec![],
                local_types: vec![],
                init_body_pc: 0,
                init_wrap_pc: 0,
                owner_module: None,
            },
        );
        jit.record_call("hot");
        jit.record_call("hot");
        assert!(jit.maybe_compile("hot", &program).is_some());
        assert!(jit.fastpath_ready("hot"));
        std::env::remove_var("SYX_JIT_FASTPATH");
        reset_jit_env_gates_for_test();
    }

    #[test]
    fn tier2_prod_default_when_unset() {
        let _guard = lock_jit_env();
        reset_jit_env_gates_for_test();
        std::env::remove_var("SYX_JIT_TIER2");
        std::env::remove_var("SYX_NIGHTLY");
        syx_config::install_runtime_config(syx_config::SyxRuntimeConfig::default());
        reset_jit_env_gates_for_test();
        assert!(JitCompiler::tier2_prod_default_enabled());
        assert!(JitCompiler::tier2_opt_in_enabled());
        reset_jit_env_gates_for_test();
    }

    #[test]
    fn tier2_config_cli_enables_without_env() {
        let _guard = lock_jit_env();
        reset_jit_env_gates_for_test();
        std::env::remove_var("SYX_JIT_TIER2");
        std::env::remove_var("SYX_NIGHTLY");
        // Simulate --no-jit then --jit via config only (env unset).
        let off = syx_config::SyxRuntimeConfig::from_cli(
            Some(false),
            None,
            true,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        syx_config::install_runtime_config(off);
        reset_jit_env_gates_for_test();
        assert!(!JitCompiler::tier2_opt_in_enabled());
        let on = syx_config::SyxRuntimeConfig::from_cli(
            Some(true),
            None,
            true,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        syx_config::install_runtime_config(on);
        reset_jit_env_gates_for_test();
        assert!(JitCompiler::tier2_opt_in_enabled());
        reset_jit_env_gates_for_test();
    }

    #[test]
    fn tier2_nightly_default_when_unset() {
        let _guard = lock_jit_env();
        reset_jit_env_gates_for_test();
        std::env::remove_var("SYX_JIT_TIER2");
        std::env::set_var("SYX_NIGHTLY", "1");
        // Force config off so nightly flag alone does not imply tier2 opt-in.
        let off = syx_config::SyxRuntimeConfig::from_cli(
            Some(false),
            None,
            true,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        syx_config::install_runtime_config(off);
        reset_jit_env_gates_for_test();
        assert!(JitCompiler::tier2_nightly_default_enabled());
        assert!(!JitCompiler::tier2_opt_in_enabled());
        std::env::remove_var("SYX_NIGHTLY");
        reset_jit_env_gates_for_test();
    }

    #[test]
    fn tier2_explicit_one_enables() {
        let _guard = lock_jit_env();
        reset_jit_env_gates_for_test();
        std::env::remove_var("SYX_NIGHTLY");
        std::env::set_var("SYX_JIT_TIER2", "1");
        reset_jit_env_gates_for_test();
        assert!(JitCompiler::tier2_opt_in_enabled());
        std::env::remove_var("SYX_JIT_TIER2");
        reset_jit_env_gates_for_test();
    }

    #[test]
    fn tier2_explicit_zero_disables_prod_default() {
        let _guard = lock_jit_env();
        reset_jit_env_gates_for_test();
        std::env::remove_var("SYX_NIGHTLY");
        std::env::set_var("SYX_JIT_TIER2", "0");
        reset_jit_env_gates_for_test();
        assert!(!JitCompiler::tier2_opt_in_enabled());
        std::env::remove_var("SYX_JIT_TIER2");
        reset_jit_env_gates_for_test();
    }

    #[test]
    fn deopt_clears_native_ready() {
        let mut jit = JitCompiler::new(1);
        jit.native_meta.insert(
            "hot".into(),
            JitNativeMeta {
                code_len: 64,
                deopt_version: 140,
                native: true,
                code_ptr: 1,
                param_count: 0,
            },
        );
        assert!(jit.native_ready("hot"));
        jit.deopt_with_reason("hot", "UnsupportedMirOp(Print)");
        assert!(!jit.native_ready("hot"));
        assert_eq!(jit.deopt_count(), 1);
        assert_eq!(jit.last_deopt_reason(), Some("UnsupportedMirOp(Print)"));
    }
}
