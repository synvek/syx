use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};

use syx_codegen::CompiledProgram;
use syx_diagnostics::{Span, SyxResult};

use crate::vm_error_at;
use syx_runtime_core::Value;

// S3-I66: process-local JIT env gate cache (unset=0, false=1, true=2).
// Hot Call path must not pay `env::var` every recursion; default remains off.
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

/// J4/J5: install Int/Bool/Nil CallHost bridge used by Cranelift trampolines.
#[cfg(feature = "jit-tier2")]
pub fn ensure_jit_host_bridge() {
    if syx_cranelift_jit::host_bridge_installed() {
        return;
    }
    syx_cranelift_jit::register_host_bridge(jit_int_host_bridge);
}

#[cfg(feature = "jit-tier2")]
fn jit_int_host_bridge(host_id: u32, args: &[i32]) -> i32 {
    use syx_stdlib::{host_fn_index_by_name, host_fn_name_for_index, host_fn_return_type, HostFnId};

    let name = syx_cranelift_jit::host_name_for_bridge(host_id)
        .or_else(|| host_fn_name_for_index(host_id).map(|s| s.to_string()))
        .unwrap_or_default();
    if name.is_empty() {
        return args.first().copied().unwrap_or(0);
    }
    if matches!(name.as_str(), "__syx_time_now_ms" | "__syx_instant_now_ms") {
        use std::time::{SystemTime, UNIX_EPOCH};
        return SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| (d.as_millis() % (1u128 << 30)) as i32)
            .unwrap_or(0);
    }
    let mut stack: Vec<Value> = args.iter().copied().map(Value::I32).collect();
    // Numeric hosts (Math.min → __syx_int_min) live past HostFnId::all().
    if let Ok(true) = crate::hosts::dispatch_numeric_host(&name, &mut stack) {
        return match stack.pop() {
            Some(Value::Bool(b)) => i32::from(b),
            Some(v) => v.as_i32(),
            None => 0,
        };
    }
    let Some(abs) = host_fn_index_by_name(&name) else {
        return args.first().copied().unwrap_or(0);
    };
    let Some(id) = HostFnId::all().get(abs as usize).copied() else {
        return args.first().copied().unwrap_or(0);
    };
    let rt = host_fn_return_type(id);
    if !matches!(rt, "Int" | "Bool" | "Nil") {
        return 0;
    }
    if let Some(host) = crate::hosts::host_fn_for(id) {
        let _ = host(&mut stack);
    }
    match stack.pop() {
        Some(Value::Bool(b)) => i32::from(b),
        Some(v) => v.as_i32(),
        None => 0,
    }
}

#[cfg(not(feature = "jit-tier2"))]
pub fn ensure_jit_host_bridge() {}

/// J6/J7: intern VM values into Cranelift tagged handles for native invoke.
#[cfg(feature = "jit-tier2")]
fn value_to_jit_i32(v: &Value) -> i32 {
    match v {
        Value::I32(x) => *x,
        Value::I64(x) if *x >= i64::from(i32::MIN) && *x <= i64::from(i32::MAX) => *x as i32,
        Value::I64(x) => *x as i32, // thin ABI truncate (matches as_i32)
        Value::Bool(b) => i32::from(*b),
        Value::Nil => 0,
        Value::Str(s) => syx_cranelift_jit::intern_str_handle(s.to_string()),
        Value::Array(items) => {
            let elems: Vec<i32> = items.iter().map(value_to_jit_i32).collect();
            syx_cranelift_jit::intern_array_handle(elems)
        }
        Value::Object(map) | Value::Dict(map) => {
            let m: std::collections::HashMap<String, i32> = map
                .iter()
                .map(|(k, val)| (k.clone(), value_to_jit_i32(val)))
                .collect();
            syx_cranelift_jit::intern_object_handle(m)
        }
        Value::ObjectRef { .. } => {
            // Include `__vtable_*` / `__type` so ObjectGet in JIT methods sees the same map.
            if let Some(fields) = Value::object_ref_all_fields(v) {
                let m: std::collections::HashMap<String, i32> = fields
                    .into_iter()
                    .map(|(k, val)| (k, value_to_jit_i32(&val)))
                    .collect();
                syx_cranelift_jit::intern_object_handle(m)
            } else {
                0
            }
        }
        Value::MutRefCell(_) | Value::HeapSlot { .. } | Value::WeakRef(_) => {
            let resolved = Value::dispatch_receiver_for_method(v.clone());
            match &resolved {
                Value::ObjectRef { .. }
                | Value::Object(_)
                | Value::Dict(_)
                | Value::Array(_)
                | Value::Str(_) => value_to_jit_i32(&resolved),
                _ => v.as_i32(),
            }
        }
        other => other.as_i32(),
    }
}

#[cfg(feature = "jit-tier2")]
fn jit_i32_to_value(n: i32) -> Value {
    match syx_cranelift_jit::materialize_native_result(n) {
        syx_cranelift_jit::NativeResult::Str(s) => Value::Str(s.into()),
        syx_cranelift_jit::NativeResult::I32(v) => {
            if syx_cranelift_jit::is_tagged_handle(v) {
                // Nested tagged payloads already expanded by materialize; plain i32.
                Value::I32(v)
            } else {
                Value::I32(v)
            }
        }
        syx_cranelift_jit::NativeResult::Array(elems) => {
            Value::Array(elems.into_iter().map(jit_i32_to_value).collect())
        }
        syx_cranelift_jit::NativeResult::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (k, jit_i32_to_value(v)))
                .collect(),
        ),
    }
}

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
/// Enable via `SYX_JIT_TIER2=1`, `syx --jit`, or (J3) production default on; disable with
/// `SYX_JIT_TIER2=0` / `--no-jit`. Unsupported ops → deopt + reason.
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
        match syx_cranelift_jit::invoke_native(&entry, &iargs) {
            Ok(n) => {
                self.native_call_count += 1;
                if let Some(g) = globals {
                    let snap = syx_cranelift_jit::snapshot_scalar_globals();
                    for (i, slot) in snap.into_iter().enumerate() {
                        if g.len() <= i {
                            g.resize(i + 1, Value::Nil);
                        }
                        // Only write back plain i32 slots (keep non-int Values intact).
                        if matches!(g[i], Value::I32(_) | Value::I64(_) | Value::Nil) {
                            g[i] = Value::I32(slot);
                        }
                    }
                }
                Ok(Some(jit_i32_to_value(n)))
            }
            Err(e) => {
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
        syx_cranelift_jit::invalidate_jit_cache();
    }

    pub fn invalidate_all(&mut self) {
        self.compiled.clear();
        self.native_meta.clear();
        self.deopt_funcs.clear();
        #[cfg(feature = "jit-tier2")]
        syx_cranelift_jit::invalidate_jit_cache();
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

    /// J3: production default is **on** (kill-switch: `SYX_JIT_TIER2=0` / `--no-jit`).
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
    syx_cranelift_jit::invalidate_jit_cache();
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
