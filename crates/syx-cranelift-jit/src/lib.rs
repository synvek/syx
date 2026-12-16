//! ADR-140 / J0–J3: Cranelift JIT tier-2 — Suite-1/2/3 MirOp lowering + native invoke.

mod jit_diag;

use std::collections::HashMap;
use std::ffi::CString;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{types, AbiParam, Block, InstBuilder, Value as ClifValue};
use cranelift_codegen::isa::CallConv;
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module};
use jit_diag::jit_error_at;
use syx_diagnostics::{Span, SyxResult};
use syx_mir::{MirFunction, MirInstr, MirModule, MirOp};
use target_lexicon::Triple;

/// Compiled tier-2 native entry metadata + callable pointer.
#[derive(Debug, Clone)]
pub struct JitNativeEntry {
    pub func_name: String,
    pub code_len: usize,
    pub deopt_version: u32,
    pub native: bool,
    /// Finalized code pointer (`*const u8` as usize). Valid while JIT module lives.
    pub code_ptr: usize,
    pub param_count: u32,
}

struct JitState {
    module: JITModule,
    func_ids: HashMap<String, FuncId>,
    entries: HashMap<String, JitNativeEntry>,
    /// Interned ConstStr payloads kept alive for native trampolines.
    interned_strings: Vec<CString>,
    print_id: Option<FuncId>,
    #[allow(dead_code)] // alternate Print symbol; print_i32 accepts tagged handles
    print_str_id: Option<FuncId>,
    load_global_id: Option<FuncId>,
    store_global_id: Option<FuncId>,
    call_host_id: Option<FuncId>,
    #[allow(dead_code)] // J2 smoke trampoline reserved for ArrayBuild re-enable
    array_build_id: Option<FuncId>,
    safepoint_id: Option<FuncId>,
    to_str_id: Option<FuncId>,
    concat_str_id: Option<FuncId>,
}

static JIT_STATE: OnceLock<Mutex<Option<JitState>>> = OnceLock::new();
static DEOPT_COUNT: AtomicU64 = AtomicU64::new(0);
static NATIVE_CALL_COUNT: AtomicU64 = AtomicU64::new(0);
static LAST_DEOPT_REASON: Mutex<Option<String>> = Mutex::new(None);
/// Process-local i32 globals for Suite-2 LoadGlobal/StoreGlobal trampolines.
static JIT_GLOBALS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
/// Interned strings accessible by handle from Print trampoline.
static JIT_STRINGS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Host call bridge: (host_id, args as i32) -> i32. Registered by VM when available.
static HOST_BRIDGE: Mutex<Option<fn(u32, &[i32]) -> i32>> = Mutex::new(None);
/// Remapped `program.host_fn_names` for CallHost index → name (set by VM before compile/invoke).
static HOST_NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// High bit tag for ConstStr / ToStr / ConcatStr handles in the i32 ABI.
const STR_TAG: i32 = 1 << 30;

/// J2: VM registers CallHost bridge (i32-only thin ABI).
pub fn register_host_bridge(f: fn(u32, &[i32]) -> i32) {
    if let Ok(mut g) = HOST_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_host_bridge() {
    if let Ok(mut g) = HOST_BRIDGE.lock() {
        *g = None;
    }
}

/// Install remapped host-name table (CallHost indices after `program_trim`).
pub fn set_host_names(names: &[String]) {
    if let Ok(mut g) = HOST_NAMES.lock() {
        *g = names.to_vec();
    }
}

pub fn clear_host_names() {
    if let Ok(mut g) = HOST_NAMES.lock() {
        g.clear();
    }
}

/// Sync VM scalar globals into the JIT trampoline table (i32 view).
pub fn set_scalar_globals(vals: &[i32]) {
    if let Ok(mut g) = JIT_GLOBALS.lock() {
        *g = vals.to_vec();
    }
}

pub fn snapshot_scalar_globals() -> Vec<i32> {
    JIT_GLOBALS
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

/// Materialize a native i32 result: tagged string handles → UTF-8 payload.
/// Only treat as string when the low bits index a live interned handle (bit30 alone
/// is not enough — large Int results like epoch-ms truncations may set that bit).
pub fn materialize_native_result(n: i32) -> NativeResult {
    if n & STR_TAG != 0 {
        let raw = (n & !STR_TAG) as u32 as usize;
        if let Ok(t) = JIT_STRINGS.lock() {
            if raw < t.len() {
                return NativeResult::Str(t[raw].clone());
            }
        }
    }
    NativeResult::I32(n)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeResult {
    I32(i32),
    Str(String),
}

fn host_name_for_idx(idx: u32) -> Option<String> {
    if let Ok(names) = HOST_NAMES.lock() {
        if let Some(n) = names.get(idx as usize) {
            return Some(n.clone());
        }
    }
    syx_stdlib::host_fn_name_for_index(idx).map(|s| s.to_string())
}

fn host_arity_for_idx(idx: u32) -> (u32, u32) {
    if let Some(name) = host_name_for_idx(idx) {
        if let Some(abs) = syx_stdlib::host_fn_index_by_name(&name) {
            return syx_stdlib::host_fn_arity(abs).unwrap_or((0, 1));
        }
    }
    syx_stdlib::host_fn_arity(idx).unwrap_or((0, 1))
}

fn jit_state_lock() -> &'static Mutex<Option<JitState>> {
    JIT_STATE.get_or_init(|| Mutex::new(None))
}

/// Tier-2 enable probe (env). Prefer `JitCompiler::tier2_opt_in_enabled` in VM for CLI config.
pub fn cranelift_jit_tier2_enabled() -> bool {
    match std::env::var("SYX_JIT_TIER2") {
        Ok(v) if v == "0" || v.eq_ignore_ascii_case("false") => false,
        Ok(v) if v == "1" || v.eq_ignore_ascii_case("true") => true,
        Ok(_) => false,
        // J3 default on when unset (CLI/--no-jit goes through syx-config in VM).
        Err(_) => true,
    }
}

/// Historical name: only true when explicitly enabled + barriers.
pub fn cranelift_jit_tier2_prod_ready() -> bool {
    cranelift_jit_tier2_enabled()
        && syx_mir::mir_opt_v25_aot_barrier_enabled()
        && cranelift_jit_tier2_smoke_seasons() >= 1
}

pub fn cranelift_jit_tier2_smoke_seasons() -> u32 {
    std::env::var("SYX_JIT_TIER2_SMOKE_SEASONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
}

pub fn cranelift_jit_deopt_version() -> u32 {
    let mut v: u32 = 140;
    if syx_mir::mir_opt_v25_aot_barrier_enabled() {
        v += 1;
    }
    v
}

pub fn deopt_count() -> u64 {
    DEOPT_COUNT.load(Ordering::Relaxed)
}

pub fn jit_native_call_count() -> u64 {
    NATIVE_CALL_COUNT.load(Ordering::Relaxed)
}

pub fn last_deopt_reason() -> Option<String> {
    LAST_DEOPT_REASON.lock().ok().and_then(|g| g.clone())
}

pub fn record_deopt_reason(reason: &str) {
    DEOPT_COUNT.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut g) = LAST_DEOPT_REASON.lock() {
        *g = Some(reason.to_string());
    }
}

fn ensure_state(state: &mut Option<JitState>) -> SyxResult<&mut JitState> {
    if state.is_none() {
        *state = Some(new_jit_state()?);
    }
    Ok(state.as_mut().expect("jit state"))
}

fn new_jit_state() -> SyxResult<JitState> {
    let triple = Triple::host();
    let isa_builder = cranelift_codegen::isa::lookup(triple)
        .map_err(|e| jit_error_at(format!("ISA lookup failed: {e}"), None, Span::DUMMY, "J001"))?;
    let mut flag_builder = settings::builder();
    flag_builder
        .set("opt_level", "speed")
        .map_err(|e| jit_error_at(e.to_string(), None, Span::DUMMY, "J001"))?;
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .map_err(|e| jit_error_at(format!("ISA build failed: {e}"), None, Span::DUMMY, "J001"))?;

    let mut jit_builder = JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
    jit_builder.symbol("syx_vm_deopt", syx_vm_deopt_trampoline as *const u8);
    jit_builder.symbol("syx_jit_print_i32", syx_jit_print_i32 as *const u8);
    jit_builder.symbol("syx_jit_print_str", syx_jit_print_str as *const u8);
    jit_builder.symbol("syx_jit_load_global", syx_jit_load_global as *const u8);
    jit_builder.symbol("syx_jit_store_global", syx_jit_store_global as *const u8);
    jit_builder.symbol("syx_jit_call_host", syx_jit_call_host as *const u8);
    jit_builder.symbol("syx_jit_array_build2", syx_jit_array_build2 as *const u8);
    jit_builder.symbol("syx_jit_safepoint", syx_jit_safepoint as *const u8);
    jit_builder.symbol("syx_jit_to_str", syx_jit_to_str as *const u8);
    jit_builder.symbol("syx_jit_concat_str", syx_jit_concat_str as *const u8);
    Ok(JitState {
        module: JITModule::new(jit_builder),
        func_ids: HashMap::new(),
        entries: HashMap::new(),
        interned_strings: Vec::new(),
        print_id: None,
        print_str_id: None,
        load_global_id: None,
        store_global_id: None,
        call_host_id: None,
        array_build_id: None,
        safepoint_id: None,
        to_str_id: None,
        concat_str_id: None,
    })
}

const JIT_MAX_ARITY: u32 = 8;

fn signature_for(param_count: u32) -> cranelift_codegen::ir::Signature {
    let mut sig = cranelift_codegen::ir::Signature::new(CallConv::SystemV);
    for _ in 0..param_count {
        sig.params.push(AbiParam::new(types::I32));
    }
    sig.returns.push(AbiParam::new(types::I32));
    sig
}

fn declare_runtime(
    state: &mut JitState,
    name: &str,
    params: u32,
    slot: fn(&mut JitState) -> &mut Option<FuncId>,
) -> SyxResult<FuncId> {
    if let Some(id) = *slot(state) {
        return Ok(id);
    }
    let sig = signature_for(params);
    let id = state
        .module
        .declare_function(name, Linkage::Import, &sig)
        .map_err(|e| jit_error_at(format!("JIT declare {name}: {e}"), None, Span::DUMMY, "J001"))?;
    *slot(state) = Some(id);
    Ok(id)
}

fn mir_ops_iter(func: &MirFunction) -> Vec<&MirInstr> {
    if !func.blocks.is_empty() {
        func.blocks
            .iter()
            .flat_map(|b| b.instructions.iter())
            .collect()
    } else {
        func.instructions.iter().collect()
    }
}

/// Observable deopt/compile-failure reason for unsupported MirOps.
pub fn unsupported_mir_op_reason(op: &MirOp) -> Option<String> {
    match op {
        MirOp::ConstI32(_)
        | MirOp::ConstNumeric { .. }
        | MirOp::ConstBool(_)
        | MirOp::ConstNil
        | MirOp::ConstStr(_)
        | MirOp::LoadLocal(_)
        | MirOp::StoreLocal(_)
        | MirOp::LoadGlobal(_)
        | MirOp::StoreGlobal(_)
        | MirOp::Add { .. }
        | MirOp::Sub { .. }
        | MirOp::Mul { .. }
        | MirOp::Div { .. }
        | MirOp::Mod { .. }
        | MirOp::Eq
        | MirOp::Ne
        | MirOp::Lt { .. }
        | MirOp::Le { .. }
        | MirOp::Gt { .. }
        | MirOp::Ge { .. }
        | MirOp::Neg { .. }
        | MirOp::Not
        | MirOp::And
        | MirOp::Or
        | MirOp::Pop
        | MirOp::Dup
        | MirOp::Jump(_)
        | MirOp::JumpIfFalse(_)
        | MirOp::Call(_)
        | MirOp::Return
        | MirOp::Print
        | MirOp::CallHost(_)
        | MirOp::ToStr
        | MirOp::ConcatStr => None,
        // ArrayBuild thin trampoline is smoke-only (≠ real VM Array); keep deopt for product path.
        other => Some(format!("UnsupportedMirOp({other:?})")),
    }
}

fn check_function_supported(func: &MirFunction) -> SyxResult<()> {
    for insn in mir_ops_iter(func) {
        if let Some(reason) = unsupported_mir_op_reason(&insn.op) {
            return Err(jit_error_at(reason, None, Span::DUMMY, "J001"));
        }
    }
    Ok(())
}

/// Compile a MIR function to native code via Cranelift JIT (tier-2).
pub fn compile_hot_function(module: &MirModule, func_name: &str) -> SyxResult<JitNativeEntry> {
    {
        let guard = jit_state_lock()
            .lock()
            .map_err(|_| jit_error_at("JIT state lock poisoned", None, Span::DUMMY, "J001"))?;
        if let Some(st) = guard.as_ref() {
            if let Some(entry) = st.entries.get(func_name) {
                return Ok(entry.clone());
            }
        }
    }

    let mir_fn = module
        .functions
        .iter()
        .find(|f| f.name == func_name)
        .ok_or_else(|| {
            jit_error_at(
                format!("JIT: unknown function {func_name}"),
                None,
                Span::DUMMY,
                "J001",
            )
        })?
        .clone();

    check_function_supported(&mir_fn)?;

    for insn in mir_ops_iter(&mir_fn) {
        if let MirOp::Call(callee) = &insn.op {
            let callee = callee.as_str();
            if callee != func_name {
                let _ = compile_hot_function(module, callee)?;
            }
        }
    }

    let mut guard = jit_state_lock()
        .lock()
        .map_err(|_| jit_error_at("JIT state lock poisoned", None, Span::DUMMY, "J001"))?;
    let state = ensure_state(&mut guard)?;

    if let Some(entry) = state.entries.get(func_name) {
        return Ok(entry.clone());
    }

    let export_name = format!("syx_jit_{func_name}");
    let sig = signature_for(mir_fn.param_count);
    let func_id = if let Some(id) = state.func_ids.get(func_name).copied() {
        id
    } else {
        let id = state
            .module
            .declare_function(&export_name, Linkage::Export, &sig)
            .map_err(|e| jit_error_at(format!("JIT declare: {e}"), None, Span::DUMMY, "J001"))?;
        state.func_ids.insert(func_name.to_string(), id);
        id
    };

    for insn in mir_ops_iter(&mir_fn) {
        if let MirOp::Call(callee) = &insn.op {
            let cname = callee.as_str();
            if !state.func_ids.contains_key(cname) {
                let cfn = module
                    .functions
                    .iter()
                    .find(|f| f.name == cname)
                    .ok_or_else(|| {
                        jit_error_at(
                            format!("JIT: unknown callee {cname}"),
                            None,
                            Span::DUMMY,
                            "J001",
                        )
                    })?;
                let csig = signature_for(cfn.param_count);
                let cid = state
                    .module
                    .declare_function(&format!("syx_jit_{cname}"), Linkage::Export, &csig)
                    .map_err(|e| {
                        jit_error_at(
                            format!("JIT declare callee: {e}"),
                            None,
                            Span::DUMMY,
                            "J001",
                        )
                    })?;
                state.func_ids.insert(cname.to_string(), cid);
            }
        }
    }

    if mir_fn.param_count > JIT_MAX_ARITY {
        return Err(jit_error_at(
            format!(
                "JIT: unsupported arity {} (max {JIT_MAX_ARITY})",
                mir_fn.param_count
            ),
            None,
            Span::DUMMY,
            "J001",
        ));
    }

    let func_ids = state.func_ids.clone();
    let mut ctx = cranelift_codegen::Context::new();
    ctx.func.signature = sig;
    {
        let mut builder_ctx = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut builder_ctx);
        if !mir_fn.blocks.is_empty() {
            lower_blocks(state, module, &mir_fn, &mut builder, &func_ids)?;
        } else {
            lower_flat(state, module, &mir_fn, &mut builder, &func_ids)?;
        }
        builder.finalize();
    }

    state
        .module
        .define_function(func_id, &mut ctx)
        .map_err(|e| jit_error_at(format!("JIT define: {e}"), None, Span::DUMMY, "J001"))?;
    state.module.clear_context(&mut ctx);
    state
        .module
        .finalize_definitions()
        .map_err(|e| jit_error_at(format!("JIT finalize: {e}"), None, Span::DUMMY, "J001"))?;

    let code_ptr = state.module.get_finalized_function(func_id);
    let code_len = ctx
        .compiled_code()
        .map(|c| c.code_buffer().len())
        .unwrap_or(0);
    if code_ptr.is_null() {
        return Err(jit_error_at(
            "JIT: null code pointer",
            None,
            Span::DUMMY,
            "J001",
        ));
    }

    let entry = JitNativeEntry {
        func_name: func_name.to_string(),
        code_len,
        deopt_version: cranelift_jit_deopt_version(),
        native: true,
        code_ptr: code_ptr as usize,
        param_count: mir_fn.param_count,
    };
    state.entries.insert(func_name.to_string(), entry.clone());
    Ok(entry)
}

fn declare_locals(
    builder: &mut FunctionBuilder<'_>,
    entry: Block,
    param_count: u32,
    local_count: u32,
) {
    builder.append_block_params_for_function_params(entry);
    builder.switch_to_block(entry);
    let params: Vec<ClifValue> = builder.block_params(entry).to_vec();
    let n = local_count.max(param_count);
    for i in 0..n {
        let var = Variable::from_u32(i);
        builder.declare_var(var, types::I32);
        if (i as usize) < params.len() && i < param_count {
            builder.def_var(var, params[i as usize]);
        } else {
            let z = builder.ins().iconst(types::I32, 0);
            builder.def_var(var, z);
        }
    }
}

fn lower_blocks(
    state: &mut JitState,
    module: &MirModule,
    mir_fn: &MirFunction,
    builder: &mut FunctionBuilder<'_>,
    func_ids: &HashMap<String, FuncId>,
) -> SyxResult<()> {
    let mut clif_blocks: HashMap<u32, Block> = HashMap::new();
    for b in &mir_fn.blocks {
        clif_blocks.insert(b.id, builder.create_block());
    }
    let entry = clif_blocks[&mir_fn.entry];
    declare_locals(
        builder,
        entry,
        mir_fn.param_count,
        mir_fn.local_count.max(mir_fn.param_count),
    );

    let mut ordered: Vec<_> = mir_fn.blocks.iter().collect();
    ordered.sort_by_key(|b| b.id);

    for b in ordered {
        let block = clif_blocks[&b.id];
        if b.id != mir_fn.entry {
            builder.switch_to_block(block);
        }
        let mut stack: Vec<ClifValue> = Vec::new();
        let mut terminated = false;
        for insn in &b.instructions {
            if emit_insn(state, module, builder, func_ids, &clif_blocks, &mut stack, insn)? {
                terminated = true;
                break;
            }
        }
        if !terminated {
            if let Some(&succ) = b.successors.first() {
                builder.ins().jump(clif_blocks[&succ], &[]);
            } else {
                let z = builder.ins().iconst(types::I32, 0);
                builder.ins().return_(&[z]);
            }
        }
    }

    for b in &mir_fn.blocks {
        builder.seal_block(clif_blocks[&b.id]);
    }
    Ok(())
}

fn lower_flat(
    state: &mut JitState,
    module: &MirModule,
    mir_fn: &MirFunction,
    builder: &mut FunctionBuilder<'_>,
    func_ids: &HashMap<String, FuncId>,
) -> SyxResult<()> {
    let entry = builder.create_block();
    declare_locals(
        builder,
        entry,
        mir_fn.param_count,
        mir_fn.local_count.max(mir_fn.param_count),
    );
    builder.seal_block(entry);

    let empty_blocks: HashMap<u32, Block> = HashMap::new();
    let mut stack: Vec<ClifValue> = Vec::new();
    let mut terminated = false;
    for insn in &mir_fn.instructions {
        if matches!(insn.op, MirOp::Jump(_) | MirOp::JumpIfFalse(_)) {
            return Err(jit_error_at(
                "UnsupportedMirOp(Jump_flat_without_blocks)",
                None,
                Span::DUMMY,
                "J001",
            ));
        }
        if emit_insn(
            state,
            module,
            builder,
            func_ids,
            &empty_blocks,
            &mut stack,
            insn,
        )? {
            terminated = true;
            break;
        }
    }
    if !terminated {
        let v = stack
            .pop()
            .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
        builder.ins().return_(&[v]);
    }
    Ok(())
}

fn pop(builder: &mut FunctionBuilder<'_>, stack: &mut Vec<ClifValue>) -> ClifValue {
    stack
        .pop()
        .unwrap_or_else(|| builder.ins().iconst(types::I32, 0))
}

/// Emit one instruction. Returns true if the block was terminated.
fn emit_insn(
    state: &mut JitState,
    module: &MirModule,
    builder: &mut FunctionBuilder<'_>,
    func_ids: &HashMap<String, FuncId>,
    clif_blocks: &HashMap<u32, Block>,
    stack: &mut Vec<ClifValue>,
    insn: &MirInstr,
) -> SyxResult<bool> {
    match &insn.op {
        MirOp::ConstI32(v) => {
            stack.push(builder.ins().iconst(types::I32, i64::from(*v)));
        }
        MirOp::ConstNumeric { bits, .. } => {
            // J1a: thin i64 → i32 low bits (Suite-2 scalar slice).
            stack.push(builder.ins().iconst(types::I32, *bits as i32 as i64));
        }
        MirOp::ConstStr(s) => {
            let handle = {
                let mut table = JIT_STRINGS.lock().map_err(|_| {
                    jit_error_at("JIT string table lock", None, Span::DUMMY, "J001")
                })?;
                let h = table.len() as i32;
                table.push(s.clone());
                h
            };
            // Keep a CString alive for pointer-based trampolines if needed later.
            if let Ok(c) = CString::new(s.as_str()) {
                state.interned_strings.push(c);
            }
            // Tag string handles in high bit so Print can distinguish from i32.
            let tagged = handle | (1 << 30);
            stack.push(builder.ins().iconst(types::I32, i64::from(tagged)));
        }
        MirOp::ConstBool(v) => {
            stack.push(builder.ins().iconst(types::I32, if *v { 1 } else { 0 }));
        }
        MirOp::ConstNil => {
            stack.push(builder.ins().iconst(types::I32, 0));
        }
        MirOp::LoadLocal(i) => {
            stack.push(builder.use_var(Variable::from_u32(*i)));
        }
        MirOp::StoreLocal(i) => {
            let v = pop(builder, stack);
            builder.def_var(Variable::from_u32(*i), v);
        }
        MirOp::Add { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().iadd(a, b));
        }
        MirOp::Sub { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().isub(a, b));
        }
        MirOp::Mul { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().imul(a, b));
        }
        MirOp::Div { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().sdiv(a, b));
        }
        MirOp::Mod { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().srem(a, b));
        }
        MirOp::Neg { .. } => {
            let a = pop(builder, stack);
            stack.push(builder.ins().ineg(a));
        }
        MirOp::Not => {
            let a = pop(builder, stack);
            let z = builder.ins().iconst(types::I32, 0);
            let c = builder.ins().icmp(IntCC::Equal, a, z);
            stack.push(builder.ins().uextend(types::I32, c));
        }
        MirOp::Eq
        | MirOp::Ne
        | MirOp::Lt { .. }
        | MirOp::Le { .. }
        | MirOp::Gt { .. }
        | MirOp::Ge { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let cc = match insn.op {
                MirOp::Eq => IntCC::Equal,
                MirOp::Ne => IntCC::NotEqual,
                MirOp::Lt { .. } => IntCC::SignedLessThan,
                MirOp::Le { .. } => IntCC::SignedLessThanOrEqual,
                MirOp::Gt { .. } => IntCC::SignedGreaterThan,
                MirOp::Ge { .. } => IntCC::SignedGreaterThanOrEqual,
                _ => unreachable!(),
            };
            let c = builder.ins().icmp(cc, a, b);
            stack.push(builder.ins().uextend(types::I32, c));
        }
        MirOp::And => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().band(a, b));
        }
        MirOp::Or => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().bor(a, b));
        }
        MirOp::Pop => {
            let _ = stack.pop();
        }
        MirOp::Dup => {
            if let Some(&v) = stack.last() {
                stack.push(v);
            }
        }
        MirOp::Jump(target) => {
            let dest = *clif_blocks.get(target).ok_or_else(|| {
                jit_error_at(
                    format!("JIT: unknown jump target {target}"),
                    None,
                    Span::DUMMY,
                    "J001",
                )
            })?;
            builder.ins().jump(dest, &[]);
            return Ok(true);
        }
        MirOp::JumpIfFalse(target) => {
            let cond = pop(builder, stack);
            let false_dest = *clif_blocks.get(target).ok_or_else(|| {
                jit_error_at(
                    format!("JIT: unknown jump target {target}"),
                    None,
                    Span::DUMMY,
                    "J001",
                )
            })?;
            let cont = builder.create_block();
            // cond != 0 → continue; cond == 0 → false_dest
            builder.ins().brif(cond, cont, &[], false_dest, &[]);
            builder.switch_to_block(cont);
            builder.seal_block(cont);
            return Ok(false);
        }
        MirOp::Call(name) => {
            let cfn = module
                .functions
                .iter()
                .find(|f| f.name == name.as_str())
                .ok_or_else(|| {
                    jit_error_at(
                        format!("JIT: unknown callee {name}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let n = cfn.param_count as usize;
            let mut args = Vec::with_capacity(n);
            for _ in 0..n {
                args.push(pop(builder, stack));
            }
            args.reverse();
            let fid = *func_ids.get(name.as_str()).ok_or_else(|| {
                jit_error_at(
                    format!("JIT: undeclared callee {name}"),
                    None,
                    Span::DUMMY,
                    "J001",
                )
            })?;
            let fref = state.module.declare_func_in_func(fid, &mut builder.func);
            let call = builder.ins().call(fref, &args);
            let rets = builder.inst_results(call);
            let ret = rets
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::Return => {
            let v = pop(builder, stack);
            builder.ins().return_(&[v]);
            return Ok(true);
        }
        MirOp::Print => {
            let v = pop(builder, stack);
            // Print trampoline decides i32 vs tagged-str handle at runtime.
            let print_i32 =
                declare_runtime(state, "syx_jit_print_i32", 1, |s| &mut s.print_id)?;
            let fref = state
                .module
                .declare_func_in_func(print_i32, &mut builder.func);
            let call = builder.ins().call(fref, &[v]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::LoadGlobal(slot) => {
            let sp = declare_runtime(state, "syx_jit_safepoint", 0, |s| &mut s.safepoint_id)?;
            let fref = state.module.declare_func_in_func(sp, &mut builder.func);
            builder.ins().call(fref, &[]);
            let id =
                declare_runtime(state, "syx_jit_load_global", 1, |s| &mut s.load_global_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let slot_v = builder.ins().iconst(types::I32, i64::from(*slot));
            let call = builder.ins().call(fref, &[slot_v]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::StoreGlobal(slot) => {
            let v = pop(builder, stack);
            let id = declare_runtime(state, "syx_jit_store_global", 2, |s| {
                &mut s.store_global_id
            })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let slot_v = builder.ins().iconst(types::I32, i64::from(*slot));
            builder.ins().call(fref, &[slot_v, v]);
        }
        MirOp::CallHost(host_id) => {
            let (pop_n, _push_n) = host_arity_for_idx(*host_id);
            if pop_n > 4 {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(CallHost({host_id}):arity>{pop_n})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let mut args = Vec::with_capacity(pop_n as usize);
            for _ in 0..pop_n {
                args.push(pop(builder, stack));
            }
            args.reverse();
            while args.len() < 4 {
                args.push(builder.ins().iconst(types::I32, 0));
            }
            let sp = declare_runtime(state, "syx_jit_safepoint", 0, |s| &mut s.safepoint_id)?;
            let fref = state.module.declare_func_in_func(sp, &mut builder.func);
            builder.ins().call(fref, &[]);
            let id =
                declare_runtime(state, "syx_jit_call_host", 5, |s| &mut s.call_host_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let hid = builder.ins().iconst(types::I32, i64::from(*host_id));
            let call = builder
                .ins()
                .call(fref, &[hid, args[0], args[1], args[2], args[3]]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ToStr => {
            let v = pop(builder, stack);
            let id = declare_runtime(state, "syx_jit_to_str", 1, |s| &mut s.to_str_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[v]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ConcatStr => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let id =
                declare_runtime(state, "syx_jit_concat_str", 2, |s| &mut s.concat_str_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[a, b]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        other => {
            return Err(jit_error_at(
                unsupported_mir_op_reason(other)
                    .unwrap_or_else(|| format!("UnsupportedMirOp({other:?})")),
                None,
                Span::DUMMY,
                "J001",
            ));
        }
    }
    Ok(false)
}

/// Call a finalized native entry with i32 args. Increments `jit_native_call_count`.
pub fn invoke_native(entry: &JitNativeEntry, args: &[i32]) -> SyxResult<i32> {
    if !entry.native || entry.code_ptr == 0 {
        return Err(jit_error_at(
            "JIT: entry not native",
            None,
            Span::DUMMY,
            "J001",
        ));
    }
    if args.len() != entry.param_count as usize {
        return Err(jit_error_at(
            format!(
                "JIT: arity mismatch for {}: expected {}, got {}",
                entry.func_name,
                entry.param_count,
                args.len()
            ),
            None,
            Span::DUMMY,
            "J001",
        ));
    }
    NATIVE_CALL_COUNT.fetch_add(1, Ordering::Relaxed);
    let ptr = entry.code_ptr as *const u8;
    let result = unsafe {
        match entry.param_count {
            0 => {
                let f: unsafe extern "C" fn() -> i32 = std::mem::transmute(ptr);
                f()
            }
            1 => {
                let f: unsafe extern "C" fn(i32) -> i32 = std::mem::transmute(ptr);
                f(args[0])
            }
            2 => {
                let f: unsafe extern "C" fn(i32, i32) -> i32 = std::mem::transmute(ptr);
                f(args[0], args[1])
            }
            3 => {
                let f: unsafe extern "C" fn(i32, i32, i32) -> i32 = std::mem::transmute(ptr);
                f(args[0], args[1], args[2])
            }
            4 => {
                let f: unsafe extern "C" fn(i32, i32, i32, i32) -> i32 = std::mem::transmute(ptr);
                f(args[0], args[1], args[2], args[3])
            }
            5 => {
                let f: unsafe extern "C" fn(i32, i32, i32, i32, i32) -> i32 =
                    std::mem::transmute(ptr);
                f(args[0], args[1], args[2], args[3], args[4])
            }
            6 => {
                let f: unsafe extern "C" fn(i32, i32, i32, i32, i32, i32) -> i32 =
                    std::mem::transmute(ptr);
                f(
                    args[0], args[1], args[2], args[3], args[4], args[5],
                )
            }
            7 => {
                let f: unsafe extern "C" fn(i32, i32, i32, i32, i32, i32, i32) -> i32 =
                    std::mem::transmute(ptr);
                f(
                    args[0], args[1], args[2], args[3], args[4], args[5], args[6],
                )
            }
            8 => {
                let f: unsafe extern "C" fn(i32, i32, i32, i32, i32, i32, i32, i32) -> i32 =
                    std::mem::transmute(ptr);
                f(
                    args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7],
                )
            }
            n => {
                return Err(jit_error_at(
                    format!("JIT: unsupported arity {n} (max {JIT_MAX_ARITY})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
        }
    };
    Ok(result)
}

/// Lookup cached entry by name (if still resident).
pub fn lookup_native_entry(func_name: &str) -> Option<JitNativeEntry> {
    let guard = jit_state_lock().lock().ok()?;
    guard.as_ref()?.entries.get(func_name).cloned()
}

/// Invalidate tier-2 cache (GC safepoint / endpoint change).
pub fn invalidate_jit_cache() {
    if let Ok(mut guard) = jit_state_lock().lock() {
        *guard = None;
    }
}

pub fn jit_cache_len() -> usize {
    jit_state_lock()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.entries.len()))
        .unwrap_or(0)
}

extern "C" fn syx_vm_deopt_trampoline() -> i32 {
    record_deopt_reason("DeoptTrampoline");
    0
}

fn intern_string(s: String) -> i32 {
    let Ok(mut table) = JIT_STRINGS.lock() else {
        return 0;
    };
    let h = table.len() as i32;
    table.push(s);
    h | STR_TAG
}

fn resolve_str_handle(handle: i32) -> String {
    let raw = handle & !STR_TAG;
    JIT_STRINGS
        .lock()
        .ok()
        .and_then(|t| t.get(raw as usize).cloned())
        .unwrap_or_default()
}

extern "C" fn syx_jit_print_i32(v: i32) -> i32 {
    if v & STR_TAG != 0 {
        let raw = (v & !STR_TAG) as u32 as usize;
        if let Ok(t) = JIT_STRINGS.lock() {
            if raw < t.len() {
                print!("{}", t[raw]);
                return v;
            }
        }
    }
    print!("{v}");
    v
}

extern "C" fn syx_jit_print_str(handle: i32) -> i32 {
    // Kept for symbol ABI; print_i32 also accepts tagged handles.
    syx_jit_print_i32(handle | STR_TAG)
}

extern "C" fn syx_jit_load_global(slot: i32) -> i32 {
    let Ok(g) = JIT_GLOBALS.lock() else {
        return 0;
    };
    g.get(slot as usize).copied().unwrap_or(0)
}

extern "C" fn syx_jit_store_global(slot: i32, value: i32) -> i32 {
    let Ok(mut g) = JIT_GLOBALS.lock() else {
        return 0;
    };
    let idx = slot as usize;
    if g.len() <= idx {
        g.resize(idx + 1, 0);
    }
    g[idx] = value;
    0
}

extern "C" fn syx_jit_call_host(host_id: i32, a0: i32, a1: i32, a2: i32, a3: i32) -> i32 {
    let args = [a0, a1, a2, a3];
    let (pop_n, _) = host_arity_for_idx(host_id as u32);
    let slice = &args[..pop_n.min(4) as usize];
    if let Ok(bridge) = HOST_BRIDGE.lock() {
        if let Some(f) = *bridge {
            return f(host_id as u32, slice);
        }
    }
    // Built-in Int hosts (no VM bridge required).
    if let Some(name) = host_name_for_idx(host_id as u32) {
        match name.as_str() {
            "__syx_time_now_ms" | "__syx_instant_now_ms" => {
                use std::time::{SystemTime, UNIX_EPOCH};
                // Keep below STR_TAG so materialize does not confuse Int with handles.
                return SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| (d.as_millis() % (1u128 << 30)) as i32)
                    .unwrap_or(0);
            }
            _ => {}
        }
    }
    slice.first().copied().unwrap_or(0)
}

extern "C" fn syx_jit_array_build2(n: i32, a0: i32, a1: i32, a2: i32, a3: i32) -> i32 {
    // Thin handle: pack count in high nibble of a process-local table index.
    let elems = [a0, a1, a2, a3];
    let take = n.clamp(0, 4) as usize;
    let payload = format!(
        "[{}]",
        elems[..take]
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    intern_string(payload)
}

extern "C" fn syx_jit_safepoint() -> i32 {
    // J2: GC/endpoint hook placeholder (VM may invalidate_jit_cache externally).
    0
}

extern "C" fn syx_jit_to_str(v: i32) -> i32 {
    if v & STR_TAG != 0 {
        return v;
    }
    intern_string(v.to_string())
}

extern "C" fn syx_jit_concat_str(a: i32, b: i32) -> i32 {
    let left = if a & STR_TAG != 0 {
        resolve_str_handle(a)
    } else {
        a.to_string()
    };
    let right = if b & STR_TAG != 0 {
        resolve_str_handle(b)
    } else {
        b.to_string()
    };
    intern_string(format!("{left}{right}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as StdMutex;
    use syx_mir::{MirBlock, MirFunction, MirInstr, MirModule, MirOp};

    /// Process-global JIT state is shared; serialize tests that compile/invoke.
    static TEST_LOCK: StdMutex<()> = StdMutex::new(());

    fn with_jit_test<R>(f: impl FnOnce() -> R) -> R {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        invalidate_jit_cache();
        clear_host_bridge();
        if let Ok(mut g) = JIT_GLOBALS.lock() {
            g.clear();
        }
        if let Ok(mut s) = JIT_STRINGS.lock() {
            s.clear();
        }
        f()
    }

    fn add_module() -> MirModule {
        MirModule {
            functions: vec![MirFunction {
                name: "add".into(),
                param_count: 2,
                local_count: 2,
                entry: 0,
                blocks: vec![MirBlock {
                    id: 0,
                    instructions: vec![
                        MirInstr {
                            dest: Some(0),
                            op: MirOp::LoadLocal(0),
                            span: None,
                        },
                        MirInstr {
                            dest: Some(1),
                            op: MirOp::LoadLocal(1),
                            span: None,
                        },
                        MirInstr {
                            dest: Some(0),
                            op: MirOp::Add {
                                kind: syx_stdlib::PLATFORM_INT.to_byte(),
                            },
                            span: None,
                        },
                        MirInstr {
                            dest: None,
                            op: MirOp::Return,
                            span: None,
                        },
                    ],
                    successors: vec![],
                }],
                instructions: vec![],
                local_names: vec![],
                local_types: vec![],
                init_body_pc: 0,
                init_wrap_pc: 0,
                owner_module: None,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn tier2_enabled_default_on() {
        std::env::remove_var("SYX_JIT_TIER2");
        assert!(cranelift_jit_tier2_enabled());
    }

    #[test]
    fn tier2_opt_out_zero() {
        std::env::set_var("SYX_JIT_TIER2", "0");
        assert!(!cranelift_jit_tier2_enabled());
        std::env::remove_var("SYX_JIT_TIER2");
    }

    #[test]
    fn compile_and_invoke_add() {
        with_jit_test(|| {
            let module = add_module();
            let entry = compile_hot_function(&module, "add").expect("jit compile");
            assert!(entry.native);
            assert_eq!(invoke_native(&entry, &[10, 5]).unwrap(), 15);
            assert!(jit_native_call_count() >= 1);
        });
    }

    fn flat_fn(name: &str, ops: Vec<MirOp>) -> MirFunction {
        MirFunction {
            name: name.into(),
            param_count: 0,
            local_count: 0,
            entry: 0,
            blocks: vec![MirBlock {
                id: 0,
                instructions: ops
                    .into_iter()
                    .map(|op| MirInstr {
                        dest: None,
                        op,
                        span: None,
                    })
                    .collect(),
                successors: vec![],
            }],
            instructions: vec![],
            local_names: vec![],
            local_types: vec![],
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }
    }

    #[test]
    fn print_compiles_and_invokes() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "print_main",
                    vec![MirOp::ConstI32(42), MirOp::Print, MirOp::Return],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "print_main").expect("print compile");
            assert!(entry.native);
            let _ = invoke_native(&entry, &[]).expect("print invoke");
        });
    }

    #[test]
    fn callhost_compiles_with_bridge() {
        with_jit_test(|| {
            register_host_bridge(|_id, args| args.first().copied().unwrap_or(7));
            let module = MirModule {
                functions: vec![flat_fn(
                    "host_main",
                    vec![
                        MirOp::ConstI32(9),
                        MirOp::CallHost(0),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "host_main").expect("CallHost compile");
            assert_eq!(invoke_native(&entry, &[]).expect("CallHost invoke"), 9);
        });
    }

    #[test]
    fn conststr_compiles_and_returns_tagged_handle() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "str_main",
                    vec![MirOp::ConstStr("hi".into()), MirOp::Return],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "str_main").expect("ConstStr compile");
            let got = invoke_native(&entry, &[]).expect("ConstStr invoke");
            assert_ne!(got & STR_TAG, 0, "expected tagged string handle, got {got}");
        });
    }

    #[test]
    fn arraybuild_refuses_with_observable_reason() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "arr_main",
                    vec![
                        MirOp::ConstI32(1),
                        MirOp::ConstI32(2),
                        MirOp::ArrayBuild(2),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "arr_main").expect_err("ArrayBuild");
            assert!(
                err.to_string().contains("UnsupportedMirOp(ArrayBuild"),
                "{err}"
            );
        });
    }

    #[test]
    fn dictbuild_refuses_with_observable_reason() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "dict_main",
                    vec![
                        MirOp::ConstI32(1),
                        MirOp::ConstI32(2),
                        MirOp::DictBuild(1),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "dict_main").expect_err("DictBuild");
            assert!(
                err.to_string().contains("UnsupportedMirOp(DictBuild"),
                "{err}"
            );
        });
    }

    #[test]
    fn jump_flat_refuses_with_observable_reason() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![MirFunction {
                    name: "jump_flat".into(),
                    param_count: 0,
                    local_count: 0,
                    entry: 0,
                    blocks: vec![],
                    instructions: vec![
                        MirInstr {
                            dest: Some(0),
                            op: MirOp::ConstI32(1),
                            span: None,
                        },
                        MirInstr {
                            dest: None,
                            op: MirOp::Jump(0),
                            span: None,
                        },
                        MirInstr {
                            dest: None,
                            op: MirOp::Return,
                            span: None,
                        },
                    ],
                    local_names: vec![],
                    local_types: vec![],
                    init_body_pc: 0,
                    init_wrap_pc: 0,
                    owner_module: None,
                }],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "jump_flat").expect_err("Jump_flat");
            assert!(
                err.to_string()
                    .contains("UnsupportedMirOp(Jump_flat_without_blocks)"),
                "{err}"
            );
        });
    }

    #[test]
    fn setbuild_refuses_with_observable_reason() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "set_main",
                    vec![
                        MirOp::ConstI32(1),
                        MirOp::ConstI32(2),
                        MirOp::SetBuild(2),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "set_main").expect_err("SetBuild");
            assert!(
                err.to_string().contains("UnsupportedMirOp(SetBuild"),
                "{err}"
            );
        });
    }

    #[test]
    fn loadglobal_store_roundtrip() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "glob_main",
                    vec![
                        MirOp::ConstI32(77),
                        MirOp::StoreGlobal(0),
                        MirOp::LoadGlobal(0),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "glob_main").expect("globals compile");
            assert_eq!(invoke_native(&entry, &[]).unwrap(), 77);
        });
    }
}
