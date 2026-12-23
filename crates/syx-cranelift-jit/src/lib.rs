//! ADR-140 / J0–J3: Cranelift JIT tier-2 — Suite-1/2/3 MirOp lowering + native invoke.

mod jit_diag;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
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
    call_indirect_id: Option<FuncId>,
    call_named_id: Option<FuncId>,
    call_witness_id: Option<FuncId>,
    call_super_id: Option<FuncId>,
    value_eq_id: Option<FuncId>,
    arr_sorted_id: Option<FuncId>,
    arr_sorted_by_id: Option<FuncId>,
    ref_eq_id: Option<FuncId>,
    make_closure_id: Option<FuncId>,
    call_closure_id: Option<FuncId>,
    array_build_id: Option<FuncId>,
    dict_build_id: Option<FuncId>,
    set_build_id: Option<FuncId>,
    safepoint_id: Option<FuncId>,
    globals_fence_id: Option<FuncId>,
    to_str_id: Option<FuncId>,
    concat_str_id: Option<FuncId>,
    rel_cmp_id: Option<FuncId>,
    narrow_check_id: Option<FuncId>,
}

static JIT_STATE: OnceLock<Mutex<Option<JitState>>> = OnceLock::new();
static DEOPT_COUNT: AtomicU64 = AtomicU64::new(0);
static NATIVE_CALL_COUNT: AtomicU64 = AtomicU64::new(0);
static LAST_DEOPT_REASON: Mutex<Option<String>> = Mutex::new(None);
/// Process-local i32 globals for Suite-2 LoadGlobal/StoreGlobal trampolines.
static JIT_GLOBALS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
/// J48: bumped on StoreGlobal so LoadGlobal is not IPA-forwarded across Calls.
static JIT_GLOBALS_GEN: AtomicU64 = AtomicU64::new(0);
/// Interned strings accessible by handle from Print trampoline.
static JIT_STRINGS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Host call bridge: (host_id, args as i32) -> i32. Registered by VM when available.
static HOST_BRIDGE: Mutex<Option<fn(u32, &[i32]) -> i32>> = Mutex::new(None);
/// J48: VM publishes StoreGlobal into live `WasmVM.globals` (slot, thin-i32 value).
static STORE_GLOBAL_BRIDGE: Mutex<Option<fn(usize, i32)>> = Mutex::new(None);
/// J17: CallIndirect bridge — (fn_idx, argc, args) -> i32. Registered by VM.
static CALL_INDIRECT_BRIDGE: Mutex<Option<fn(u32, u32, &[i32]) -> i32>> = Mutex::new(None);
/// J25: CallWitness bridge — same ABI as CallIndirect (method fn index + args).
static CALL_WITNESS_BRIDGE: Mutex<Option<fn(u32, u32, &[i32]) -> i32>> = Mutex::new(None);
/// J29: CallSuper bridge — static super call (fn_idx, argc, args); init may pass self+params.
static CALL_SUPER_BRIDGE: Mutex<Option<fn(u32, u32, &[i32]) -> i32>> = Mutex::new(None);
/// J33: ValueEq bridge — (left, right) -> bool as i32 (0/1).
static VALUE_EQ_BRIDGE: Mutex<Option<fn(i32, i32) -> i32>> = Mutex::new(None);
/// J37: ArrSorted — (array_handle) -> sorted array handle (no closure).
static ARR_SORTED_BRIDGE: Mutex<Option<fn(i32) -> i32>> = Mutex::new(None);
/// `sorted(by:)` — (array_handle, closure_handle) -> sorted array handle.
static ARR_SORTED_BY_BRIDGE: Mutex<Option<fn(i32, i32) -> i32>> = Mutex::new(None);
thread_local! {
    static JIT_PRINT_LOG: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}
/// J39: RefEq — identity compare (left, right) -> bool as i32 (0/1).
static REF_EQ_BRIDGE: Mutex<Option<fn(i32, i32) -> i32>> = Mutex::new(None);
/// J21: MakeClosure — (fn_idx, cap_count, captures) -> closure handle.
static MAKE_CLOSURE_BRIDGE: Mutex<Option<fn(u32, u32, &[i32]) -> i32>> = Mutex::new(None);
/// J21: CallClosure — (closure_h, argc, args) -> i32 result.
static CALL_CLOSURE_BRIDGE: Mutex<Option<fn(i32, u32, &[i32]) -> i32>> = Mutex::new(None);
/// J17: ConstFnIndex name → CompiledProgram function index (set by VM before compile).
static FN_INDEX_TABLE: OnceLock<Mutex<HashMap<String, u32>>> = OnceLock::new();

fn fn_index_table() -> &'static Mutex<HashMap<String, u32>> {
    FN_INDEX_TABLE.get_or_init(|| Mutex::new(HashMap::new()))
}
/// Remapped `program.host_fn_names` for CallHost index → name (set by VM before compile/invoke).
static HOST_NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// High bit tags for heap-ish handles in the i32 ABI (mutually exclusive).
const STR_TAG: i32 = 1 << 30;
const ARR_TAG: i32 = 1 << 29;
const OBJ_TAG: i32 = 1 << 28;
const ITR_TAG: i32 = 1 << 27;
/// J9: live VM `Value` handle (ObjectRef / Dict / Array / …) — not a shallow field copy.
pub const VAL_TAG: i32 = 1 << 26;
/// J18: distinct from plain Int 0 so Nil round-trips through thin i32 ABI.
pub const NIL_TAG: i32 = 1 << 25;
/// J47: Bool thin-ABI tag — low bit is the payload (`BOOL_TAG` = false, `BOOL_TAG|1` = true).
/// Plain `0`/`1` collide with Int and break `== false` after native CallHost → VM materialize.
pub const BOOL_TAG: i32 = 1 << 24;

/// Mask of non-VAL heap tags (for VAL_TAG collision checks with plain Int).
pub fn str_arr_obj_itr_mask() -> i32 {
    STR_TAG | ARR_TAG | OBJ_TAG | ITR_TAG
}

/// Pack a Bool into the thin i32 ABI (tagged so `resolve` restores `Value::Bool`).
pub fn bool_to_jit_i32(b: bool) -> i32 {
    BOOL_TAG | i32::from(b)
}

/// True when `n` is a J47 Bool thin-ABI handle (`BOOL_TAG` or `BOOL_TAG|1` only).
pub fn is_bool_handle(n: i32) -> bool {
    (n & !1) == BOOL_TAG
}

/// Process-local array / object / iterator tables (J6–J7 thin heap).
static JIT_ARRAYS: Mutex<Vec<Vec<i32>>> = Mutex::new(Vec::new());
static JIT_OBJECTS: Mutex<Vec<std::collections::HashMap<String, i32>>> = Mutex::new(Vec::new());
static JIT_ITERS: Mutex<Vec<(i32, usize)>> = Mutex::new(Vec::new());

/// J51: DictBuild trampoline — n + 32 flat k/v (pad to 16 pairs).
pub type DictBuildFn = fn(
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
    i32,
) -> i32;

/// J51: SetBuild / ArrayBuild trampoline — n + 16 flat elems.
pub type SetBuildFn =
    fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32;

/// J9/J13/J14: VM heap bridge for Object/Dict/Set + for-in iterators.
#[derive(Clone, Copy)]
pub struct HeapBridge {
    pub object_get: fn(i32, i32) -> i32,
    pub object_set: fn(i32, i32, i32) -> i32,
    /// DictBuild(n≤16): n + 32 flat k/v slots (padded).
    pub dict_build: DictBuildFn,
    /// SetBuild(n≤16): flat elems padded to 16; returns VAL_TAG Set.
    pub set_build: SetBuildFn,
    /// MakeIterator → VAL_TAG Iterator (Static materialization; Witness → empty next).
    pub make_iterator: fn(i32) -> i32,
    /// IteratorNext → bool; writes updated iter/elem via [`store_iter_next_slots`].
    pub iterator_next: fn(i32) -> i32,
    /// Print a VAL_TAG / heap value (VM `value_to_display`); return handle unchanged.
    pub print_value: fn(i32) -> i32,
    /// Convert VAL_TAG to STR_TAG for ToStr/ConcatStr (or return input if already str).
    pub value_to_str: fn(i32) -> i32,
    /// J41: ArrayGet on VAL_TAG live Arrays (Process.args / split tokens).
    pub array_get: fn(i32, i32) -> i32,
    /// J41: ArraySet on VAL_TAG live Arrays.
    pub array_set: fn(i32, i32, i32) -> i32,
    /// ArrayBuild(n≤16): n + 16 flat elems; returns VAL_TAG HeapSlot Array.
    pub array_build: SetBuildFn,
}

/// TLS slots for IteratorNext multi-value stack ABI (updated_iter, elem).
static ITER_NEXT_ITER: AtomicI32 = AtomicI32::new(0);
static ITER_NEXT_ELEM: AtomicI32 = AtomicI32::new(0);

/// Called from VM heap trampoline before returning IteratorNext bool.
pub fn store_iter_next_slots(iter: i32, elem: i32) {
    ITER_NEXT_ITER.store(iter, Ordering::SeqCst);
    ITER_NEXT_ELEM.store(elem, Ordering::SeqCst);
}

static HEAP_BRIDGE: Mutex<Option<HeapBridge>> = Mutex::new(None);

/// Set when a JIT host call is denied so later Print / CallHost cannot continue.
static JIT_HOST_ABORT: AtomicI32 = AtomicI32::new(0);
/// Same-sign narrowing NumericCast OOR from the native trampoline.
static JIT_NARROW_ERR: Mutex<Option<syx_diagnostics::SyxDiagnostic>> = Mutex::new(None);

pub fn take_jit_narrow_err() -> Option<syx_diagnostics::SyxDiagnostic> {
    JIT_NARROW_ERR.lock().ok().and_then(|mut g| g.take())
}

pub fn set_jit_narrow_err(err: syx_diagnostics::SyxDiagnostic) {
    if let Ok(mut g) = JIT_NARROW_ERR.lock() {
        *g = Some(err);
    }
    set_jit_host_abort(true);
}

pub fn set_jit_host_abort(aborted: bool) {
    JIT_HOST_ABORT.store(i32::from(aborted), Ordering::SeqCst);
}

pub fn jit_host_aborted() -> bool {
    JIT_HOST_ABORT.load(Ordering::SeqCst) != 0
}

/// J2/J5: VM registers CallHost bridge (i32-only thin ABI).
pub fn register_host_bridge(f: fn(u32, &[i32]) -> i32) {
    if let Ok(mut g) = HOST_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn register_store_global_bridge(f: fn(usize, i32)) {
    if let Ok(mut g) = STORE_GLOBAL_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_store_global_bridge() {
    if let Ok(mut g) = STORE_GLOBAL_BRIDGE.lock() {
        *g = None;
    }
}

pub fn store_global_bridge_installed() -> bool {
    STORE_GLOBAL_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

fn publish_global_to_active_vm(slot: usize, value: i32) {
    let f = STORE_GLOBAL_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        f(slot, value);
    }
}

pub fn clear_host_bridge() {
    if let Ok(mut g) = HOST_BRIDGE.lock() {
        *g = None;
    }
}

pub fn host_bridge_installed() -> bool {
    HOST_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// J17: install CallIndirect dispatcher (vtable / witness fn index → invoke).
pub fn register_call_indirect_bridge(f: fn(u32, u32, &[i32]) -> i32) {
    if let Ok(mut g) = CALL_INDIRECT_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_call_indirect_bridge() {
    if let Ok(mut g) = CALL_INDIRECT_BRIDGE.lock() {
        *g = None;
    }
}

pub fn call_indirect_bridge_installed() -> bool {
    CALL_INDIRECT_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// J25: install CallWitness dispatcher (protocol method table index).
pub fn register_call_witness_bridge(f: fn(u32, u32, &[i32]) -> i32) {
    if let Ok(mut g) = CALL_WITNESS_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_call_witness_bridge() {
    if let Ok(mut g) = CALL_WITNESS_BRIDGE.lock() {
        *g = None;
    }
}

pub fn call_witness_bridge_installed() -> bool {
    CALL_WITNESS_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// J29: install CallSuper dispatcher (static super method / super.init).
pub fn register_call_super_bridge(f: fn(u32, u32, &[i32]) -> i32) {
    if let Ok(mut g) = CALL_SUPER_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_call_super_bridge() {
    if let Ok(mut g) = CALL_SUPER_BRIDGE.lock() {
        *g = None;
    }
}

pub fn call_super_bridge_installed() -> bool {
    CALL_SUPER_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// J33: install ValueEq dispatcher (`value_equals` via VM handles).
pub fn register_value_eq_bridge(f: fn(i32, i32) -> i32) {
    if let Ok(mut g) = VALUE_EQ_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_value_eq_bridge() {
    if let Ok(mut g) = VALUE_EQ_BRIDGE.lock() {
        *g = None;
    }
}

pub fn value_eq_bridge_installed() -> bool {
    VALUE_EQ_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// J37: install ArrSorted dispatcher (default compare, no closure).
pub fn register_arr_sorted_bridge(f: fn(i32) -> i32) {
    if let Ok(mut g) = ARR_SORTED_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_arr_sorted_bridge() {
    if let Ok(mut g) = ARR_SORTED_BRIDGE.lock() {
        *g = None;
    }
}

pub fn arr_sorted_bridge_installed() -> bool {
    ARR_SORTED_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// `sorted(by:)` dispatcher — (array, closure) -> sorted array handle.
pub fn register_arr_sorted_by_bridge(f: fn(i32, i32) -> i32) {
    if let Ok(mut g) = ARR_SORTED_BY_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn arr_sorted_by_bridge_installed() -> bool {
    ARR_SORTED_BY_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// Record JIT `print` lines (in addition to stdout) for differential tests.
pub fn begin_jit_print_capture() {
    JIT_PRINT_LOG.with(|log| *log.borrow_mut() = Some(Vec::new()));
}

pub fn take_jit_print_capture() -> Vec<String> {
    JIT_PRINT_LOG.with(|log| log.borrow_mut().take().unwrap_or_default())
}

/// Record a print line when embed/differential capture is active.
pub fn record_jit_print_line(line: &str) {
    record_jit_print(line);
}

/// J39: install RefEq dispatcher (`value_identical` via VM handles).
pub fn register_ref_eq_bridge(f: fn(i32, i32) -> i32) {
    if let Ok(mut g) = REF_EQ_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_ref_eq_bridge() {
    if let Ok(mut g) = REF_EQ_BRIDGE.lock() {
        *g = None;
    }
}

pub fn ref_eq_bridge_installed() -> bool {
    REF_EQ_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// J21: install MakeClosure dispatcher.
pub fn register_make_closure_bridge(f: fn(u32, u32, &[i32]) -> i32) {
    if let Ok(mut g) = MAKE_CLOSURE_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_make_closure_bridge() {
    if let Ok(mut g) = MAKE_CLOSURE_BRIDGE.lock() {
        *g = None;
    }
}

pub fn make_closure_bridge_installed() -> bool {
    MAKE_CLOSURE_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

/// J21: install CallClosure dispatcher.
pub fn register_call_closure_bridge(f: fn(i32, u32, &[i32]) -> i32) {
    if let Ok(mut g) = CALL_CLOSURE_BRIDGE.lock() {
        *g = Some(f);
    }
}

pub fn clear_call_closure_bridge() {
    if let Ok(mut g) = CALL_CLOSURE_BRIDGE.lock() {
        *g = None;
    }
}

pub fn call_closure_bridge_installed() -> bool {
    CALL_CLOSURE_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

pub fn closure_bridges_installed() -> bool {
    make_closure_bridge_installed() && call_closure_bridge_installed()
}

/// Install function-name → index table for ConstFnIndex (vtable / witness slots).
pub fn set_fn_index_table(entries: &[(String, u32)]) {
    if let Ok(mut g) = fn_index_table().lock() {
        g.clear();
        for (name, idx) in entries {
            g.insert(name.clone(), *idx);
        }
    }
}

pub fn clear_fn_index_table() {
    if let Ok(mut g) = fn_index_table().lock() {
        g.clear();
    }
}

fn resolve_fn_index(name: &str) -> i32 {
    fn_index_table()
        .lock()
        .ok()
        .and_then(|g| g.get(name).copied())
        .map(|i| i as i32)
        .unwrap_or(-1)
}

/// Rust-side CallIndirect (Witness IteratorNext / tests).
pub fn dispatch_call_indirect(fn_idx: u32, args: &[i32]) -> i32 {
    let argc = args.len() as u32;
    let f = CALL_INDIRECT_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(fn_idx, argc, args);
    }
    NIL_TAG
}

/// Rust-side CallClosure (HOF / tests).
pub fn dispatch_call_closure(closure_h: i32, args: &[i32]) -> i32 {
    let argc = args.len() as u32;
    let f = CALL_CLOSURE_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(closure_h, argc, args);
    }
    NIL_TAG
}

/// J9: install VM-backed Object/Dict trampolines.
pub fn register_heap_bridge(bridge: HeapBridge) {
    if let Ok(mut g) = HEAP_BRIDGE.lock() {
        *g = Some(bridge);
    }
}

pub fn clear_heap_bridge() {
    if let Ok(mut g) = HEAP_BRIDGE.lock() {
        *g = None;
    }
}

pub fn heap_bridge_installed() -> bool {
    HEAP_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| ()))
        .is_some()
}

fn is_builtin_int_host(name: &str) -> bool {
    matches!(name, "__syx_time_now_ms" | "__syx_instant_now_ms")
}

/// J4: ConstNumeric only for integer kinds whose payload fits the thin i32 ABI
/// without silent high-bit loss. Floats / oversized ints deopt.
fn const_numeric_kind_supported(kind: u8, bits: u64) -> bool {
    use syx_stdlib::NumericKind;
    match NumericKind::from_byte(kind).map(syx_stdlib::resolve_alias) {
        Some(NumericKind::I8 | NumericKind::I16 | NumericKind::I32) => true,
        Some(NumericKind::U8 | NumericKind::U16 | NumericKind::U32) => true,
        Some(NumericKind::I64 | NumericKind::Int) => {
            let v = bits as i64;
            v >= i64::from(i32::MIN) && v <= i64::from(i32::MAX)
        }
        Some(NumericKind::U64 | NumericKind::UInt) => bits <= i32::MAX as u64,
        _ => false,
    }
}

/// J34: bit ops supported when kind resolves to an i32-fit integer.
fn bit_op_kind_supported(kind: u8) -> bool {
    use syx_stdlib::NumericKind;
    matches!(
        NumericKind::from_byte(kind).map(syx_stdlib::resolve_alias),
        Some(
            NumericKind::I8
                | NumericKind::I16
                | NumericKind::I32
                | NumericKind::I64
                | NumericKind::Int
                | NumericKind::U8
                | NumericKind::U16
                | NumericKind::U32
                | NumericKind::U64
                | NumericKind::UInt
        )
    )
}

/// J34: NumericCast when both ends are i32-fit integers.
fn numeric_cast_kinds_supported(from: u8, to: u8) -> bool {
    bit_op_kind_supported(from) && bit_op_kind_supported(to)
}

/// Emit i32-ABI NumericCast truncation / sign-extend in Cranelift IR.
fn emit_numeric_cast_i32(
    builder: &mut FunctionBuilder<'_>,
    to_kind: u8,
    a: ClifValue,
) -> SyxResult<ClifValue> {
    use syx_stdlib::NumericKind;
    let Some(kind) = NumericKind::from_byte(to_kind).map(syx_stdlib::resolve_alias) else {
        return Err(jit_error_at(
            format!("UnsupportedMirOp(NumericCast_to={to_kind})"),
            None,
            Span::DUMMY,
            "J001",
        ));
    };
    Ok(match kind {
        NumericKind::I8 => {
            let sh = builder.ins().iconst(types::I32, 24);
            let t = builder.ins().ishl(a, sh);
            builder.ins().sshr(t, sh)
        }
        NumericKind::U8 => {
            let m = builder.ins().iconst(types::I32, 0xff);
            builder.ins().band(a, m)
        }
        NumericKind::I16 => {
            let sh = builder.ins().iconst(types::I32, 16);
            let t = builder.ins().ishl(a, sh);
            builder.ins().sshr(t, sh)
        }
        NumericKind::U16 => {
            let m = builder.ins().iconst(types::I32, 0xffff);
            builder.ins().band(a, m)
        }
        NumericKind::I32
        | NumericKind::U32
        | NumericKind::Int
        | NumericKind::UInt
        | NumericKind::I64
        | NumericKind::U64 => a,
        _ => {
            return Err(jit_error_at(
                format!("UnsupportedMirOp(NumericCast_to={to_kind})"),
                None,
                Span::DUMMY,
                "J001",
            ));
        }
    })
}

/// Same-sign narrowing NumericCast must raise R003 on OOR, matching the interpreter.
fn emit_numeric_cast_range_check(
    builder: &mut FunctionBuilder<'_>,
    state: &mut JitState,
    from_kind: u8,
    to_kind: u8,
    a: ClifValue,
) -> SyxResult<()> {
    use syx_stdlib::{is_integer_narrowing, NumericKind};
    let Some(from) = NumericKind::from_byte(from_kind) else {
        return Ok(());
    };
    let Some(to) = NumericKind::from_byte(to_kind) else {
        return Ok(());
    };
    if !is_integer_narrowing(from, to) {
        return Ok(());
    }
    let check = declare_runtime(state, "syx_jit_narrow_check", 2, |s| &mut s.narrow_check_id)?;
    let fref = state.module.declare_func_in_func(check, &mut builder.func);
    let kind_v = builder.ins().iconst(types::I32, i64::from(to_kind));
    builder.ins().call(fref, &[a, kind_v]);
    Ok(())
}

/// J37: thin CallHost Value returns allowed for collections/strings whitelist.
fn callhost_value_surface_ok(rt: &str) -> bool {
    matches!(
        rt,
        "Int"
            | "Bool"
            | "Nil"
            | "UInt"
            | "String"
            | "Array"
            | "Dictionary"
            | "Set"
            | "Object"
            | "Optional"
    ) || rt.starts_with("Int")
}

/// J41/J44: Array HOF CallHost via Value + `execute_closure` (map/filter/reduce/flat_map).
fn callhost_hof_excluded(_name: &str) -> bool {
    false
}

fn callhost_value_name_ok(name: &str) -> bool {
    // J50: sync host.io File/Env/Process (not Http / watcher / async File).
    if name.contains("_async") || name.contains("_watcher_") {
        return false;
    }
    name.starts_with("__syx_str_")
        || name.starts_with("__syx_array_")
        || name.starts_with("__syx_set_")
        || name.starts_with("__syx_dict_")
        // J47: stdlib.time_path thin Hosts (Time/Instant/DateTime/FilePath); not File/Http.
        || name.starts_with("__syx_path_")
        || name.starts_with("__syx_time_")
        || name.starts_with("__syx_instant_")
        || name.starts_with("__syx_datetime_")
        // J50: host.io File / Env / Process (String/Array Value surfaces).
        || name.starts_with("__syx_file_")
        || name.starts_with("__syx_env_")
        || name.starts_with("__syx_process_")
}

/// J45: `__syx_random_next_int64` is 0|1-arg; pick pop count from call-site stack height.
fn callhost_pop_count(host_id: u32, stack_len: usize) -> u32 {
    let name = host_name_for_idx(host_id).unwrap_or_default();
    if name == "__syx_random_next_int64" {
        return stack_len.min(1) as u32;
    }
    host_arity_for_idx(host_id).0
}

/// J4/J5/J37: CallHost with bridge; Int/Bool/Nil always; Value surfaces for collections/strings.
fn callhost_supported(host_id: u32) -> Result<(), String> {
    let name = host_name_for_idx(host_id).unwrap_or_default();
    if !host_bridge_installed() && !is_builtin_int_host(&name) {
        return Err("UnsupportedMirOp(CallHost_no_bridge)".into());
    }
    if name.is_empty() {
        return Ok(());
    }
    if callhost_hof_excluded(&name) {
        return Err(format!("UnsupportedMirOp(CallHost_hof:{name})"));
    }
    // Numeric / Int hosts outside HostFnId::all() (e.g. __syx_int_min).
    if let Some(entry) = syx_stdlib::lookup_numeric_host(&name) {
        let rt = entry.return_surface;
        if callhost_value_surface_ok(rt) {
            return Ok(());
        }
        return Err(format!("UnsupportedMirOp(CallHost_non_int:{rt})"));
    }
    if let Some(entry) = syx_stdlib::lookup_collection_host(&name) {
        if callhost_value_surface_ok(entry.return_surface) {
            return Ok(());
        }
        // J41: reduce is value-polymorphic (`Unknown`) but thin ABI + intern is safe.
        if matches!(
            entry.op,
            syx_stdlib::CollectionHostOp::Reduce | syx_stdlib::CollectionHostOp::RemoveAt
        ) {
            return Ok(());
        }
        return Err(format!(
            "UnsupportedMirOp(CallHost_non_int:{})",
            entry.return_surface
        ));
    }
    // Result.ok/err return a Dict (VAL_TAG); isOk/isErr return Bool (BOOL_TAG).
    // `host_return_type_by_name` does not list them, so they must be accepted here
    // or CallHost falls through and the bridge returns the payload unchanged.
    if syx_stdlib::lookup_result_host(&name).is_some() {
        return Ok(());
    }
    if let Some(rt) = syx_stdlib::host_return_type_by_name(&name) {
        if callhost_value_surface_ok(rt)
            && (callhost_value_name_ok(&name) || matches!(rt, "Int" | "Bool" | "Nil" | "UInt"))
        {
            return Ok(());
        }
        if !callhost_value_surface_ok(rt) {
            return Err(format!("UnsupportedMirOp(CallHost_non_int:{rt})"));
        }
        if !callhost_value_name_ok(&name) {
            return Err(format!("UnsupportedMirOp(CallHost_non_int:{rt})"));
        }
    }
    if let Some(abs) = syx_stdlib::host_fn_index_by_name(&name) {
        if let Some(id) = syx_stdlib::HostFnId::all().get(abs as usize).copied() {
            let rt = syx_stdlib::host_fn_return_type(id);
            if matches!(rt, "Int" | "Bool" | "Nil") {
                return Ok(());
            }
            if callhost_value_surface_ok(rt) && callhost_value_name_ok(&name) {
                return Ok(());
            }
            return Err(format!("UnsupportedMirOp(CallHost_non_int:{rt})"));
        }
    }
    Ok(())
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
    JIT_GLOBALS_GEN.fetch_add(1, Ordering::SeqCst);
}

pub fn snapshot_scalar_globals() -> Vec<i32> {
    JIT_GLOBALS.lock().map(|g| g.clone()).unwrap_or_default()
}

/// Materialize a native i32 result: tagged handles → Value-friendly payloads.
pub fn materialize_native_result(n: i32) -> NativeResult {
    if n & STR_TAG != 0 {
        let raw = (n & !STR_TAG) as u32 as usize;
        if let Ok(t) = JIT_STRINGS.lock() {
            if raw < t.len() {
                return NativeResult::Str(t[raw].clone());
            }
        }
    }
    if n & ARR_TAG != 0 {
        let raw = (n & !ARR_TAG) as u32 as usize;
        if let Ok(t) = JIT_ARRAYS.lock() {
            if raw < t.len() {
                return NativeResult::Array(t[raw].clone());
            }
        }
    }
    if n & OBJ_TAG != 0 {
        let raw = (n & !OBJ_TAG) as u32 as usize;
        if let Ok(t) = JIT_OBJECTS.lock() {
            if let Some(map) = t.get(raw) {
                return NativeResult::Object(map.clone());
            }
        }
    }
    NativeResult::I32(n)
}

/// Intern a UTF-8 string into the JIT string table (tagged handle).
pub fn intern_str_handle(s: impl Into<String>) -> i32 {
    intern_string(s.into())
}

/// Intern an i32 element vector as a tagged array handle.
pub fn intern_array_handle(elems: Vec<i32>) -> i32 {
    let Ok(mut table) = JIT_ARRAYS.lock() else {
        return 0;
    };
    let h = table.len() as i32;
    table.push(elems);
    h | ARR_TAG
}

/// Intern a string→i32 map as a tagged object handle (field values may themselves be tagged).
pub fn intern_object_handle(map: std::collections::HashMap<String, i32>) -> i32 {
    let Ok(mut table) = JIT_OBJECTS.lock() else {
        return 0;
    };
    let h = table.len() as i32;
    table.push(map);
    h | OBJ_TAG
}

/// True when `n` carries a heap tag (string / array / object / iterator / VM value / Bool).
pub fn is_tagged_handle(n: i32) -> bool {
    n & (STR_TAG | ARR_TAG | OBJ_TAG | ITR_TAG | VAL_TAG | BOOL_TAG) != 0
}

/// Resolve a ConstStr / interned string handle to UTF-8 (for VM heap key lookup).
pub fn resolve_str_handle_pub(handle: i32) -> Option<String> {
    if handle & STR_TAG == 0 {
        return None;
    }
    let raw = (handle & !STR_TAG) as u32 as usize;
    JIT_STRINGS.lock().ok().and_then(|t| t.get(raw).cloned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeResult {
    I32(i32),
    Str(String),
    Array(Vec<i32>),
    Object(std::collections::HashMap<String, i32>),
}

fn host_name_for_idx(idx: u32) -> Option<String> {
    if let Ok(names) = HOST_NAMES.lock() {
        if let Some(n) = names.get(idx as usize) {
            return Some(n.clone());
        }
    }
    syx_stdlib::host_fn_name_for_index(idx).map(|s| s.to_string())
}

/// Public name resolve for VM host bridge (remapped table first).
pub fn host_name_for_bridge(idx: u32) -> Option<String> {
    host_name_for_idx(idx)
}

fn host_arity_for_idx(idx: u32) -> (u32, u32) {
    if let Some(name) = host_name_for_idx(idx) {
        if let Some(entry) = syx_stdlib::lookup_numeric_host(&name) {
            use syx_stdlib::NumericHostOp;
            return match entry.op {
                NumericHostOp::Abs => (1, 1),
                NumericHostOp::Min
                | NumericHostOp::Max
                | NumericHostOp::Add
                | NumericHostOp::AddAssign
                | NumericHostOp::SubAssign
                | NumericHostOp::Eq
                | NumericHostOp::Ne
                | NumericHostOp::Lt
                | NumericHostOp::Le
                | NumericHostOp::Gt
                | NumericHostOp::Ge
                | NumericHostOp::Compare => (2, 1),
            };
        }
        if let Some(entry) = syx_stdlib::lookup_collection_host(&name) {
            use syx_stdlib::CollectionHostOp;
            return match entry.op {
                CollectionHostOp::Reduce => (3, 1),
                CollectionHostOp::Joined
                | CollectionHostOp::Contains
                | CollectionHostOp::ContainsKey
                | CollectionHostOp::Insert
                | CollectionHostOp::Remove
                | CollectionHostOp::Union
                | CollectionHostOp::Intersection
                | CollectionHostOp::Subtraction
                | CollectionHostOp::RemoveAt
                | CollectionHostOp::MapValues
                | CollectionHostOp::Merge
                | CollectionHostOp::DictForEach
                | CollectionHostOp::SetForEach
                | CollectionHostOp::Get
                | CollectionHostOp::Set
                | CollectionHostOp::Map
                | CollectionHostOp::Filter
                | CollectionHostOp::ContainsWhere
                | CollectionHostOp::AllSatisfy => (2, 1),
                CollectionHostOp::Sorted
                | CollectionHostOp::Reverse
                | CollectionHostOp::Len
                | CollectionHostOp::Count
                | CollectionHostOp::Keys
                | CollectionHostOp::Values
                | CollectionHostOp::PopLast
                | CollectionHostOp::First
                | CollectionHostOp::Last
                | CollectionHostOp::IsEmpty => (1, 1),
            };
        }
        // Result hosts sit past HostFnId. After program_trim the CallHost index is
        // dense, so `host_fn_arity(idx)` would read a different HostFn (FileWrite
        // arity 2 for `__syx_result_is_err` → pad 0). All four ops are unary.
        if syx_stdlib::lookup_result_host(&name).is_some() {
            return (1, 1);
        }
        if let Some(abs) = syx_stdlib::host_fn_index_by_name(&name) {
            if let Some(a) = syx_stdlib::host_fn_arity(abs) {
                return a;
            }
            // Numeric indices sit past HostFnId::all(); default binary Int hosts.
            if syx_stdlib::lookup_numeric_host(&name).is_some() {
                return (2, 1);
            }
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
        // 0.6.1 / M18: default on when unset (CLI/--no-jit goes through syx-config in VM).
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
    // J45: CallHost trampoline gained argc (random 0|1-arg).
    // M22: host default call conv so Apple aarch64 stack args match extern "C".
    let mut v: u32 = 146;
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
    jit_builder.symbol("syx_jit_call_indirect", syx_jit_call_indirect as *const u8);
    jit_builder.symbol("syx_jit_call_named", syx_jit_call_named as *const u8);
    jit_builder.symbol("syx_jit_call_witness", syx_jit_call_witness as *const u8);
    jit_builder.symbol("syx_jit_call_super", syx_jit_call_super as *const u8);
    jit_builder.symbol("syx_jit_value_eq", syx_jit_value_eq as *const u8);
    jit_builder.symbol("syx_jit_arr_sorted", syx_jit_arr_sorted as *const u8);
    jit_builder.symbol("syx_jit_arr_sorted_by", syx_jit_arr_sorted_by as *const u8);
    jit_builder.symbol("syx_jit_ref_eq", syx_jit_ref_eq as *const u8);
    jit_builder.symbol("syx_jit_make_closure", syx_jit_make_closure as *const u8);
    jit_builder.symbol("syx_jit_call_closure", syx_jit_call_closure as *const u8);
    jit_builder.symbol(
        "syx_jit_resolve_fn_index",
        syx_jit_resolve_fn_index as *const u8,
    );
    jit_builder.symbol("syx_jit_array_build", syx_jit_array_build as *const u8);
    jit_builder.symbol("syx_jit_array_get", syx_jit_array_get as *const u8);
    jit_builder.symbol("syx_jit_array_set", syx_jit_array_set as *const u8);
    jit_builder.symbol("syx_jit_object_get", syx_jit_object_get as *const u8);
    jit_builder.symbol("syx_jit_object_set", syx_jit_object_set as *const u8);
    jit_builder.symbol("syx_jit_dict_build", syx_jit_dict_build as *const u8);
    jit_builder.symbol("syx_jit_set_build", syx_jit_set_build as *const u8);
    jit_builder.symbol("syx_jit_make_iter", syx_jit_make_iter as *const u8);
    jit_builder.symbol("syx_jit_iter_next", syx_jit_iter_next as *const u8);
    jit_builder.symbol(
        "syx_jit_iter_next_iter",
        syx_jit_iter_next_iter as *const u8,
    );
    jit_builder.symbol(
        "syx_jit_iter_next_elem",
        syx_jit_iter_next_elem as *const u8,
    );
    jit_builder.symbol("syx_jit_safepoint", syx_jit_safepoint as *const u8);
    jit_builder.symbol("syx_jit_globals_fence", syx_jit_globals_fence as *const u8);
    jit_builder.symbol("syx_jit_globals_gen", syx_jit_globals_gen as *const u8);
    jit_builder.symbol("syx_jit_to_str", syx_jit_to_str as *const u8);
    jit_builder.symbol("syx_jit_concat_str", syx_jit_concat_str as *const u8);
    jit_builder.symbol("syx_jit_rel_cmp", syx_jit_rel_cmp as *const u8);
    jit_builder.symbol("syx_jit_narrow_check", syx_jit_narrow_check as *const u8);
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
        call_indirect_id: None,
        call_named_id: None,
        call_witness_id: None,
        call_super_id: None,
        value_eq_id: None,
        arr_sorted_id: None,
        arr_sorted_by_id: None,
        ref_eq_id: None,
        make_closure_id: None,
        call_closure_id: None,
        array_build_id: None,
        dict_build_id: None,
        set_build_id: None,
        safepoint_id: None,
        globals_fence_id: None,
        to_str_id: None,
        concat_str_id: None,
        rel_cmp_id: None,
        narrow_check_id: None,
    })
}

const JIT_MAX_ARITY: u32 = 8;

fn signature_for(param_count: u32) -> cranelift_codegen::ir::Signature {
    // Host default, not a hardcoded SystemV. Apple aarch64 packs i32 stack
    // arguments at 4 bytes; SystemV gives each stack argument an 8-byte slot.
    // Trampolines wider than 8 args (DictBuild / ArrayBuild / SetBuild) then
    // disagree with `extern "C"` and the second stack argument onward is wrong.
    let mut sig = cranelift_codegen::ir::Signature::new(CallConv::triple_default(&Triple::host()));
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
        .map_err(|e| {
            jit_error_at(
                format!("JIT declare {name}: {e}"),
                None,
                Span::DUMMY,
                "J001",
            )
        })?;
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
        | MirOp::ToStr
        | MirOp::ConcatStr
        | MirOp::ArrayGet
        | MirOp::ArraySet => None,
        // J9: ObjectGet/Set allowed only with VM heap bridge (live Value handles).
        MirOp::ObjectGet | MirOp::FieldGet | MirOp::ObjectSet => {
            if heap_bridge_installed() {
                None
            } else {
                Some("UnsupportedMirOp(ObjectGet_needs_vm_heap)".into())
            }
        }
        // J13: MakeIterator/IteratorNext when VM heap bridge installs multi-value ABI.
        MirOp::MakeIterator | MirOp::IteratorNext => {
            if heap_bridge_installed() {
                None
            } else {
                Some(format!(
                    "UnsupportedMirOp({}_needs_vm_heap)",
                    match op {
                        MirOp::MakeIterator => "MakeIterator",
                        _ => "IteratorNext",
                    }
                ))
            }
        }
        MirOp::ConstNumeric { kind, bits } => {
            if const_numeric_kind_supported(*kind, *bits) {
                None
            } else {
                Some("UnsupportedMirOp(ConstNumeric_non_i32)".into())
            }
        }
        MirOp::CallHost(id) => match callhost_supported(*id) {
            Ok(()) => None,
            Err(reason) => Some(reason),
        },
        // J17: ConstFnIndex for vtable/witness slots (needs name→index table).
        MirOp::ConstFnIndex(_) => None,
        // J17: CallIndirect when VM dispatcher is installed (argc ≤ 8).
        MirOp::CallIndirect(n) => {
            if *n > JIT_MAX_ARITY {
                Some(format!("UnsupportedMirOp(CallIndirect_arity>{n})"))
            } else if call_indirect_bridge_installed() {
                None
            } else {
                Some("UnsupportedMirOp(CallIndirect_needs_vm_bridge)".into())
            }
        }
        // J21: MakeClosure / CallClosure when VM closure bridges are installed.
        MirOp::MakeClosure(_, cap) => {
            if *cap > JIT_MAX_ARITY {
                Some(format!("UnsupportedMirOp(MakeClosure_captures>{cap})"))
            } else if closure_bridges_installed() {
                None
            } else {
                Some("UnsupportedMirOp(MakeClosure_needs_vm_bridge)".into())
            }
        }
        MirOp::CallClosure(_) => {
            if closure_bridges_installed() {
                None
            } else {
                Some("UnsupportedMirOp(CallClosure_needs_vm_bridge)".into())
            }
        }
        // J25: CallWitness / OpaqueValueEq when VM witness bridge is installed.
        MirOp::CallWitness(_, _) | MirOp::OpaqueValueEq => {
            if call_witness_bridge_installed() {
                None
            } else {
                Some("UnsupportedMirOp(CallWitness_needs_vm_bridge)".into())
            }
        }
        // J29: CallSuper when VM super bridge is installed (arity checked at emit).
        MirOp::CallSuper(_) => {
            if call_super_bridge_installed() {
                None
            } else {
                Some("UnsupportedMirOp(CallSuper_needs_vm_bridge)".into())
            }
        }
        // J33: ValueEq / ValueNe when VM equality bridge is installed.
        MirOp::ValueEq | MirOp::ValueNe => {
            if value_eq_bridge_installed() {
                None
            } else {
                Some("UnsupportedMirOp(ValueEq_needs_vm_bridge)".into())
            }
        }
        // J39: RefEq / RefNe when VM identity bridge is installed.
        MirOp::RefEq | MirOp::RefNe => {
            if ref_eq_bridge_installed() {
                None
            } else {
                Some("UnsupportedMirOp(RefEq_needs_vm_bridge)".into())
            }
        }
        // J37: ArrSorted (default compare) when bridge installed.
        MirOp::ArrSorted => {
            if arr_sorted_bridge_installed() {
                None
            } else {
                Some("UnsupportedMirOp(ArrSorted_needs_vm_bridge)".into())
            }
        }
        // J34: JumpIfNil (nil tagged as NIL_TAG in thin ABI).
        MirOp::JumpIfNil(_) => None,
        // J34: i32-width bit ops + NumericCast (kinds that fit i32 ABI).
        MirOp::BitAnd { kind }
        | MirOp::BitOr { kind }
        | MirOp::BitXor { kind }
        | MirOp::Shl { kind }
        | MirOp::Shr { kind }
        | MirOp::BitNot { kind } => {
            if bit_op_kind_supported(*kind) {
                None
            } else {
                Some(format!("UnsupportedMirOp(BitOp_kind={kind})"))
            }
        }
        MirOp::NumericCast { from, to } => {
            if numeric_cast_kinds_supported(*from, *to) {
                None
            } else {
                Some(format!("UnsupportedMirOp(NumericCast_{from}->{to})"))
            }
        }
        MirOp::ArrayBuild(n) if *n <= 16 => None,
        // J51: DictBuild ≤16 (was ≤8).
        MirOp::DictBuild(n) if *n <= 16 && heap_bridge_installed() => None,
        MirOp::SetBuild(n) if *n <= 16 && heap_bridge_installed() => None,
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

/// Spill slots for carrying the VM operand stack across MIR jumps (`??` / joins).
/// Placed above normal locals so they never clash with MIR `LoadLocal`/`StoreLocal`.
const JIT_STACK_SPILL_BASE: u32 = 0x4000;
const JIT_STACK_SPILL_MAX: u32 = 16;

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
    // J34: operand-stack spill slots for Jump / JumpIfNil joins.
    let z = builder.ins().iconst(types::I32, 0);
    for i in 0..JIT_STACK_SPILL_MAX {
        let var = Variable::from_u32(JIT_STACK_SPILL_BASE + i);
        builder.declare_var(var, types::I32);
        builder.def_var(var, z);
    }
}

fn spill_stack_to_locals(builder: &mut FunctionBuilder<'_>, stack: &[ClifValue]) {
    // Def every spill slot so join reloads never see a stale undef/init-0 from a
    // shorter predecessor (if-expr arms after Call/Print pollution).
    let z = builder.ins().iconst(types::I32, 0);
    for i in 0..JIT_STACK_SPILL_MAX as usize {
        let v = stack.get(i).copied().unwrap_or(z);
        builder.def_var(Variable::from_u32(JIT_STACK_SPILL_BASE + i as u32), v);
    }
}

fn reload_stack_from_locals(builder: &mut FunctionBuilder<'_>, height: usize) -> Vec<ClifValue> {
    let n = height.min(JIT_STACK_SPILL_MAX as usize);
    let mut stack = Vec::with_capacity(n);
    for i in 0..n {
        stack.push(builder.use_var(Variable::from_u32(JIT_STACK_SPILL_BASE + i as u32)));
    }
    stack
}

/// Entry stack height per MIR block (VM operand stack carried across jumps).
/// JumpIfNil non-nil fallthrough restores the peeked value (unlike floor Δ=(1,0)).
/// Joins take the **max** height (spill/reload pads via [`reload_stack_from_locals`]).
fn compute_block_entry_stack_heights(
    module: &MirModule,
    mir_fn: &MirFunction,
) -> HashMap<u32, usize> {
    // Call arity for height tracking (empty map → Call effect is None and
    // silently leaves a polluted height across if-expr joins — J44).
    let callee_arity: HashMap<&str, u32> = module
        .functions
        .iter()
        .map(|f| (f.name.as_str(), f.param_count))
        .collect();
    let mut entry_h: HashMap<u32, usize> = HashMap::new();
    entry_h.insert(mir_fn.entry, 0);
    let mut changed = true;
    let mut guard = 0usize;
    while changed && guard < mir_fn.blocks.len().saturating_mul(8).max(8) {
        guard += 1;
        changed = false;
        for b in &mir_fn.blocks {
            let Some(&mut_h) = entry_h.get(&b.id) else {
                continue;
            };
            let mut h = mut_h as i32;
            let raise = |t: u32, th: usize, map: &mut HashMap<u32, usize>, ch: &mut bool| {
                let cur = map.get(&t).copied().unwrap_or(0);
                if th > cur {
                    map.insert(t, th);
                    *ch = true;
                } else if !map.contains_key(&t) {
                    map.insert(t, th);
                    *ch = true;
                }
            };
            let mut closure_on_top = false;
            for insn in &b.instructions {
                match &insn.op {
                    MirOp::Jump(t) => {
                        let th = h.max(0) as usize;
                        raise(*t, th, &mut entry_h, &mut changed);
                        break;
                    }
                    MirOp::JumpIfFalse(t) => {
                        h = (h - 1).max(0);
                        // JumpIfFalse edges do not carry the operand stack (for-in /
                        // short-circuit targets start empty); only Jump/JumpIfNil do.
                        raise(*t, 0, &mut entry_h, &mut changed);
                        // fallthrough keeps h after pop
                    }
                    MirOp::JumpIfNil(t) => {
                        // nil edge: value popped; non-nil: value restored (h unchanged)
                        let nil_h = (h - 1).max(0) as usize;
                        raise(*t, nil_h, &mut entry_h, &mut changed);
                        // fallthrough: restore → h unchanged
                    }
                    MirOp::Return | MirOp::Throw | MirOp::ReturnErr => break,
                    // JIT IteratorNext pushes [iter, elem, bool] (multi-value ABI).
                    MirOp::IteratorNext => {
                        h = (h - 1).max(0) + 3;
                    }
                    MirOp::Call(name)
                    | MirOp::ActorCall(name)
                    | MirOp::ActorSend(name)
                    | MirOp::TaskSpawn(name)
                    | MirOp::CallSuper(name) => {
                        if let Some(&n) = callee_arity.get(name.as_str()) {
                            h = (h - n as i32).max(0) + 1;
                        }
                    }
                    MirOp::CallHost(id) => {
                        // J45: random_next_int64 uses call-site height (0|1).
                        let pop = callhost_pop_count(*id, h.max(0) as usize) as i32;
                        h = (h - pop).max(0) + 1;
                    }
                    // sorted(by:) consumes the closure that MakeClosure just pushed.
                    MirOp::ArrSorted if closure_on_top => {
                        h = (h - 2).max(0) + 1;
                    }
                    // Emit pops the whole operand stack (closure + args) and
                    // pushes one result, so the height after the call is 1.
                    // The generic effect `(1, 1)` leaves a padded 0 on joins,
                    // and `Optional.map` then stores or prints that 0.
                    MirOp::CallClosure(argc) => {
                        h = (h - *argc as i32 - 1).max(0) + 1;
                    }
                    other => {
                        // Best-effort height track for join params; unknown → leave h.
                        if let Some((pops, pushes)) =
                            syx_mir::mir_op_stack_effect(other, &Default::default(), &[])
                        {
                            h = (h - pops as i32).max(0) + pushes as i32;
                        }
                    }
                }
                closure_on_top = matches!(insn.op, MirOp::MakeClosure(_, _));
            }
            if !b.instructions.iter().any(|i| {
                matches!(
                    i.op,
                    MirOp::Jump(_) | MirOp::Return | MirOp::Throw | MirOp::ReturnErr
                )
            }) {
                // JumpIfFalse/Nil fallthrough may still list a successor edge.
                if let Some(&succ) = b.successors.first() {
                    // Prefer explicit Jump target already raised; for pure fallthrough use h.
                    let ends_cond = b
                        .instructions
                        .iter()
                        .any(|i| matches!(i.op, MirOp::JumpIfFalse(_) | MirOp::JumpIfNil(_)));
                    if !ends_cond {
                        raise(succ, h.max(0) as usize, &mut entry_h, &mut changed);
                    }
                }
            }
        }
    }
    entry_h
}

fn lower_blocks(
    state: &mut JitState,
    module: &MirModule,
    mir_fn: &MirFunction,
    builder: &mut FunctionBuilder<'_>,
    func_ids: &HashMap<String, FuncId>,
) -> SyxResult<()> {
    let entry_heights = compute_block_entry_stack_heights(module, mir_fn);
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
        let mut stack: Vec<ClifValue> = if b.id == mir_fn.entry {
            Vec::new()
        } else {
            let h = entry_heights.get(&b.id).copied().unwrap_or(0);
            reload_stack_from_locals(builder, h)
        };
        let mut terminated = false;
        let mut closure_on_top = false;
        for insn in &b.instructions {
            if emit_insn(
                state,
                module,
                builder,
                func_ids,
                &clif_blocks,
                &mut stack,
                closure_on_top,
                insn,
            )? {
                terminated = true;
                break;
            }
            closure_on_top = matches!(insn.op, MirOp::MakeClosure(_, _));
        }
        if !terminated {
            if let Some(&succ) = b.successors.first() {
                spill_stack_to_locals(builder, &stack);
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
    let mut closure_on_top = false;
    for insn in &mir_fn.instructions {
        if matches!(
            insn.op,
            MirOp::Jump(_) | MirOp::JumpIfFalse(_) | MirOp::JumpIfNil(_)
        ) {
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
            closure_on_top,
            insn,
        )? {
            terminated = true;
            break;
        }
        closure_on_top = matches!(insn.op, MirOp::MakeClosure(_, _));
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

/// J47: normalize thin-ABI value to Cranelift truthiness (0/1) for `brif` / `Not`.
/// `BOOL_TAG|0` is falsy; `NIL_TAG` is falsy; plain 0 is falsy; other non-zero is truthy.
fn emit_thin_abi_truthy(builder: &mut FunctionBuilder<'_>, v: ClifValue) -> ClifValue {
    let bool_tag = builder.ins().iconst(types::I32, i64::from(BOOL_TAG));
    let nil_tag = builder.ins().iconst(types::I32, i64::from(NIL_TAG));
    let zero = builder.ins().iconst(types::I32, 0);
    let one = builder.ins().iconst(types::I32, 1);
    let masked = builder.ins().band(v, bool_tag);
    let is_bool = builder.ins().icmp(IntCC::NotEqual, masked, zero);
    let bool_bit = builder.ins().band(v, one);
    let is_nil = builder.ins().icmp(IntCC::Equal, v, nil_tag);
    let is_zero = builder.ins().icmp(IntCC::Equal, v, zero);
    let plain_falsy = builder.ins().bor(is_nil, is_zero);
    // select(cond, if_true, if_false): falsy → 0, else → 1
    let plain_truthy = builder.ins().select(plain_falsy, zero, one);
    builder.ins().select(is_bool, bool_bit, plain_truthy)
}

/// Emit one instruction. Returns true if the block was terminated.
fn emit_insn(
    state: &mut JitState,
    module: &MirModule,
    builder: &mut FunctionBuilder<'_>,
    func_ids: &HashMap<String, FuncId>,
    clif_blocks: &HashMap<u32, Block>,
    stack: &mut Vec<ClifValue>,
    closure_on_top: bool,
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
            stack.push(
                builder
                    .ins()
                    .iconst(types::I32, i64::from(bool_to_jit_i32(*v))),
            );
        }
        MirOp::ConstNil => {
            // Must match `intern_jit_value(Nil)` — bare 0 is I32(0), not Nil.
            stack.push(builder.ins().iconst(types::I32, crate::NIL_TAG as i64));
        }
        MirOp::LoadLocal(i) => {
            stack.push(builder.use_var(Variable::from_u32(*i)));
        }
        MirOp::StoreLocal(i) => {
            let v = pop(builder, stack);
            builder.def_var(Variable::from_u32(*i), v);
        }
        MirOp::Add { kind } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let r = builder.ins().iadd(a, b);
            stack.push(emit_numeric_cast_i32(builder, *kind, r)?);
        }
        MirOp::Sub { kind } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let r = builder.ins().isub(a, b);
            stack.push(emit_numeric_cast_i32(builder, *kind, r)?);
        }
        MirOp::Mul { kind } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let r = builder.ins().imul(a, b);
            stack.push(emit_numeric_cast_i32(builder, *kind, r)?);
        }
        MirOp::Div { kind } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let r = builder.ins().sdiv(a, b);
            stack.push(emit_numeric_cast_i32(builder, *kind, r)?);
        }
        MirOp::Mod { kind } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let r = builder.ins().srem(a, b);
            stack.push(emit_numeric_cast_i32(builder, *kind, r)?);
        }
        MirOp::Neg { kind } => {
            let a = pop(builder, stack);
            let r = builder.ins().ineg(a);
            stack.push(emit_numeric_cast_i32(builder, *kind, r)?);
        }
        MirOp::Not => {
            let a = pop(builder, stack);
            let truthy = emit_thin_abi_truthy(builder, a);
            let z = builder.ins().iconst(types::I32, 0);
            let c = builder.ins().icmp(IntCC::Equal, truthy, z);
            // Keep Bool tag so `!a == true` / ValueEq stays typed.
            let bit = builder.ins().uextend(types::I32, c);
            let tag = builder.ins().iconst(types::I32, i64::from(BOOL_TAG));
            stack.push(builder.ins().bor(tag, bit));
        }
        MirOp::Eq | MirOp::Ne => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let cc = match insn.op {
                MirOp::Eq => IntCC::Equal,
                MirOp::Ne => IntCC::NotEqual,
                _ => unreachable!(),
            };
            let c = builder.ins().icmp(cc, a, b);
            // Tag as Bool so `print(3 > 2)` is `true`, not the raw 0/1.
            let bit = builder.ins().uextend(types::I32, c);
            let tag = builder.ins().iconst(types::I32, i64::from(BOOL_TAG));
            stack.push(builder.ins().bor(tag, bit));
        }
        // String handles are intern indices, not code units. `<`/`>` must
        // compare UTF-8 (VM `text_value_ordering`); plain icmp follows intern order.
        MirOp::Lt { .. } | MirOp::Le { .. } | MirOp::Gt { .. } | MirOp::Ge { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let op = match insn.op {
                MirOp::Lt { .. } => 0,
                MirOp::Le { .. } => 1,
                MirOp::Gt { .. } => 2,
                MirOp::Ge { .. } => 3,
                _ => unreachable!(),
            };
            let op_v = builder.ins().iconst(types::I32, i64::from(op));
            let id = declare_runtime(state, "syx_jit_rel_cmp", 3, |s| &mut s.rel_cmp_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[op_v, a, b]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, i64::from(BOOL_TAG)));
            stack.push(ret);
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
        // J34: i32-width bitwise (Int / fixed-width integer kinds in thin ABI).
        MirOp::BitAnd { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().band(a, b));
        }
        MirOp::BitOr { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().bor(a, b));
        }
        MirOp::BitXor { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().bxor(a, b));
        }
        MirOp::Shl { kind } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            let r = builder.ins().ishl(a, b);
            stack.push(emit_numeric_cast_i32(builder, *kind, r)?);
        }
        MirOp::Shr { .. } => {
            let b = pop(builder, stack);
            let a = pop(builder, stack);
            stack.push(builder.ins().sshr(a, b));
        }
        MirOp::BitNot { .. } => {
            let a = pop(builder, stack);
            stack.push(builder.ins().bnot(a));
        }
        MirOp::NumericCast { from, to } => {
            let a = pop(builder, stack);
            emit_numeric_cast_range_check(builder, state, *from, *to, a)?;
            let casted = emit_numeric_cast_i32(builder, *to, a)?;
            stack.push(casted);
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
            // Spill operand stack so the successor can reload (`??` join).
            spill_stack_to_locals(builder, stack);
            builder.ins().jump(dest, &[]);
            stack.clear();
            return Ok(true);
        }
        MirOp::JumpIfFalse(target) => {
            let cond = pop(builder, stack);
            let truthy = emit_thin_abi_truthy(builder, cond);
            let false_dest = *clif_blocks.get(target).ok_or_else(|| {
                jit_error_at(
                    format!("JIT: unknown jump target {target}"),
                    None,
                    Span::DUMMY,
                    "J001",
                )
            })?;
            let cont = builder.create_block();
            // JumpIfFalse does not spill; targets expect empty stack (for-in / &&).
            builder.ins().brif(truthy, cont, &[], false_dest, &[]);
            builder.switch_to_block(cont);
            builder.seal_block(cont);
            return Ok(false);
        }
        MirOp::JumpIfNil(target) => {
            // VM: pop; if Nil → jump; else push back and fall through.
            let v = pop(builder, stack);
            let nil_dest = *clif_blocks.get(target).ok_or_else(|| {
                jit_error_at(
                    format!("JIT: unknown jump target {target}"),
                    None,
                    Span::DUMMY,
                    "J001",
                )
            })?;
            let cont = builder.create_block();
            let nil_c = builder.ins().iconst(types::I32, crate::NIL_TAG as i64);
            let is_nil = builder.ins().icmp(IntCC::Equal, v, nil_c);
            // Spill post-pop stack for the nil edge; non-nil restores `v` on cont.
            spill_stack_to_locals(builder, stack);
            builder.ins().brif(is_nil, nil_dest, &[], cont, &[]);
            builder.switch_to_block(cont);
            builder.seal_block(cont);
            stack.push(v);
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
            if n as u32 > JIT_MAX_ARITY {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(Call_arity>{n})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let mut args = Vec::with_capacity(n);
            for _ in 0..n {
                args.push(pop(builder, stack));
            }
            args.reverse();
            // M17 / P1-5 #5: prefer in-module FuncRef when declared (self-recursion and
            // same-module callees). Avoids syx_jit_call_named → VM re-entry on every call.
            // Fall back to J48 trampoline when the callee FuncId is not in this module
            // (keeps LoadGlobal/StoreGlobal IPA fence for opaque cross-boundary calls).
            let ret = if let Some(&callee_id) = func_ids.get(name.as_str()) {
                let fref = state
                    .module
                    .declare_func_in_func(callee_id, &mut builder.func);
                let call = builder.ins().call(fref, &args);
                builder
                    .inst_results(call)
                    .first()
                    .copied()
                    .unwrap_or_else(|| builder.ins().iconst(types::I32, 0))
            } else {
                while args.len() < JIT_MAX_ARITY as usize {
                    args.push(builder.ins().iconst(types::I32, 0));
                }
                let name_h = intern_string(name.to_string());
                let name_v = builder.ins().iconst(types::I32, i64::from(name_h));
                let argc_v = builder.ins().iconst(types::I32, i64::from(n as u32));
                let id =
                    declare_runtime(state, "syx_jit_call_named", 10, |s| &mut s.call_named_id)?;
                let fref = state.module.declare_func_in_func(id, &mut builder.func);
                let call = builder.ins().call(
                    fref,
                    &[
                        name_v, argc_v, args[0], args[1], args[2], args[3], args[4], args[5],
                        args[6], args[7],
                    ],
                );
                builder
                    .inst_results(call)
                    .first()
                    .copied()
                    .unwrap_or_else(|| builder.ins().iconst(types::I32, 0))
            };
            stack.push(ret);
        }
        MirOp::ConstFnIndex(name) => {
            // Runtime resolve via string table so FN_INDEX_TABLE is always current
            // (vtable slots in class init).
            let name_h = intern_string(name.clone());
            let id = state
                .module
                .declare_function(
                    "syx_jit_resolve_fn_index",
                    Linkage::Import,
                    &signature_for(1),
                )
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare resolve_fn_index: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let nh = builder.ins().iconst(types::I32, i64::from(name_h));
            let call = builder.ins().call(fref, &[nh]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, -1));
            stack.push(ret);
        }
        MirOp::CallIndirect(argc) => {
            // Stack: [...args (argc), fn_idx]; pop fn_idx then argc args (VM order).
            let argc = *argc;
            if argc > JIT_MAX_ARITY {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(CallIndirect_arity>{argc})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let fn_idx = pop(builder, stack);
            let mut args = Vec::with_capacity(argc as usize);
            for _ in 0..argc {
                args.push(pop(builder, stack));
            }
            args.reverse();
            while args.len() < 8 {
                args.push(builder.ins().iconst(types::I32, 0));
            }
            let id = declare_runtime(state, "syx_jit_call_indirect", 10, |s| {
                &mut s.call_indirect_id
            })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let argc_v = builder.ins().iconst(types::I32, i64::from(argc));
            let call = builder.ins().call(
                fref,
                &[
                    fn_idx, argc_v, args[0], args[1], args[2], args[3], args[4], args[5], args[6],
                    args[7],
                ],
            );
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::CallWitness(_protocol, method) => {
            // VM: drain func.param_count args (includes self); method is fn table index.
            let method = *method;
            let argc = module
                .functions
                .get(method as usize)
                .map(|f| f.param_count)
                .unwrap_or(1);
            if argc > JIT_MAX_ARITY {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(CallWitness_arity>{argc})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let mut args = Vec::with_capacity(argc as usize);
            for _ in 0..argc {
                args.push(pop(builder, stack));
            }
            args.reverse();
            while args.len() < 8 {
                args.push(builder.ins().iconst(types::I32, 0));
            }
            let id = declare_runtime(state, "syx_jit_call_witness", 10, |s| {
                &mut s.call_witness_id
            })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let method_v = builder.ins().iconst(types::I32, i64::from(method));
            let argc_v = builder.ins().iconst(types::I32, i64::from(argc));
            let call = builder.ins().call(
                fref,
                &[
                    method_v, argc_v, args[0], args[1], args[2], args[3], args[4], args[5],
                    args[6], args[7],
                ],
            );
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::CallSuper(name) => {
            // Stack: [self, ...args] matching VM CallSuper; init may have self + param_count.
            let cfn = module
                .functions
                .iter()
                .find(|f| f.name == name.as_str())
                .ok_or_else(|| {
                    jit_error_at(
                        format!("JIT: unknown CallSuper callee {name}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let param_count = cfn.param_count;
            let is_super_init = name.ends_with("_init") && cfn.init_body_pc > 0;
            let argc = if is_super_init {
                param_count.saturating_add(1)
            } else {
                param_count
            };
            if argc > JIT_MAX_ARITY {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(CallSuper_arity>{argc})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let mut args = Vec::with_capacity(argc as usize);
            for _ in 0..argc {
                args.push(pop(builder, stack));
            }
            args.reverse();
            while args.len() < 8 {
                args.push(builder.ins().iconst(types::I32, 0));
            }
            let name_h = intern_string(name.to_string());
            let resolve_id = state
                .module
                .declare_function(
                    "syx_jit_resolve_fn_index",
                    Linkage::Import,
                    &signature_for(1),
                )
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare resolve_fn_index: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref_r = state
                .module
                .declare_func_in_func(resolve_id, &mut builder.func);
            let nh = builder.ins().iconst(types::I32, i64::from(name_h));
            let call_r = builder.ins().call(fref_r, &[nh]);
            let fn_idx = builder
                .inst_results(call_r)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, -1));
            let id = declare_runtime(state, "syx_jit_call_super", 10, |s| &mut s.call_super_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let argc_v = builder.ins().iconst(types::I32, i64::from(argc));
            let call = builder.ins().call(
                fref,
                &[
                    fn_idx, argc_v, args[0], args[1], args[2], args[3], args[4], args[5], args[6],
                    args[7],
                ],
            );
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ValueEq | MirOp::ValueNe => {
            let right = pop(builder, stack);
            let left = pop(builder, stack);
            let id = declare_runtime(state, "syx_jit_value_eq", 2, |s| &mut s.value_eq_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[left, right]);
            let mut ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            if matches!(insn.op, MirOp::ValueNe) {
                let truthy = emit_thin_abi_truthy(builder, ret);
                let z = builder.ins().iconst(types::I32, 0);
                let c = builder.ins().icmp(IntCC::Equal, truthy, z);
                let bit = builder.ins().uextend(types::I32, c);
                let tag = builder.ins().iconst(types::I32, i64::from(BOOL_TAG));
                ret = builder.ins().bor(tag, bit);
            }
            stack.push(ret);
        }
        MirOp::RefEq | MirOp::RefNe => {
            let right = pop(builder, stack);
            let left = pop(builder, stack);
            let id = declare_runtime(state, "syx_jit_ref_eq", 2, |s| &mut s.ref_eq_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[left, right]);
            let mut ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            if matches!(insn.op, MirOp::RefNe) {
                let truthy = emit_thin_abi_truthy(builder, ret);
                let z = builder.ins().iconst(types::I32, 0);
                let c = builder.ins().icmp(IntCC::Equal, truthy, z);
                let bit = builder.ins().uextend(types::I32, c);
                let tag = builder.ins().iconst(types::I32, i64::from(BOOL_TAG));
                ret = builder.ins().bor(tag, bit);
            }
            stack.push(ret);
        }
        MirOp::ArrSorted => {
            // `sorted(by:)` lowers the closure immediately above the receiver.
            if closure_on_top && stack.len() >= 2 {
                let closure = pop(builder, stack);
                let arr = pop(builder, stack);
                let id = declare_runtime(state, "syx_jit_arr_sorted_by", 2, |s| {
                    &mut s.arr_sorted_by_id
                })?;
                let fref = state.module.declare_func_in_func(id, &mut builder.func);
                let call = builder.ins().call(fref, &[arr, closure]);
                let ret = builder
                    .inst_results(call)
                    .first()
                    .copied()
                    .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
                stack.push(ret);
            } else {
                // Thin path: no optional closure on stack (`.sorted()` without `by:`).
                let arr = pop(builder, stack);
                let id = declare_runtime(state, "syx_jit_arr_sorted", 1, |s| &mut s.arr_sorted_id)?;
                let fref = state.module.declare_func_in_func(id, &mut builder.func);
                let call = builder.ins().call(fref, &[arr]);
                let ret = builder
                    .inst_results(call)
                    .first()
                    .copied()
                    .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
                stack.push(ret);
            }
        }
        MirOp::OpaqueValueEq => {
            // Codegen maps this to CallWitness(0, __syx_opaque_equatable_eq).
            let right = pop(builder, stack);
            let left = pop(builder, stack);
            let name_h = intern_string("__syx_opaque_equatable_eq".into());
            let resolve_id = state
                .module
                .declare_function(
                    "syx_jit_resolve_fn_index",
                    Linkage::Import,
                    &signature_for(1),
                )
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare resolve_fn_index: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref_r = state
                .module
                .declare_func_in_func(resolve_id, &mut builder.func);
            let nh = builder.ins().iconst(types::I32, i64::from(name_h));
            let call_r = builder.ins().call(fref_r, &[nh]);
            let method_v = builder
                .inst_results(call_r)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, -1));
            let z = builder.ins().iconst(types::I32, 0);
            let id = declare_runtime(state, "syx_jit_call_witness", 10, |s| {
                &mut s.call_witness_id
            })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let argc_v = builder.ins().iconst(types::I32, 2);
            let call = builder
                .ins()
                .call(fref, &[method_v, argc_v, left, right, z, z, z, z, z, z]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::MakeClosure(name, cap) => {
            // Stack: [...captures (cap)]; resolve name → fn_idx; push Closure handle.
            let cap = *cap;
            if cap > JIT_MAX_ARITY {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(MakeClosure_captures>{cap})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let mut caps = Vec::with_capacity(cap as usize);
            for _ in 0..cap {
                caps.push(pop(builder, stack));
            }
            caps.reverse();
            while caps.len() < 8 {
                caps.push(builder.ins().iconst(types::I32, 0));
            }
            let name_h = intern_string(name.to_string());
            let resolve_id = state
                .module
                .declare_function(
                    "syx_jit_resolve_fn_index",
                    Linkage::Import,
                    &signature_for(1),
                )
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare resolve_fn_index: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref_r = state
                .module
                .declare_func_in_func(resolve_id, &mut builder.func);
            let nh = builder.ins().iconst(types::I32, i64::from(name_h));
            let call_r = builder.ins().call(fref_r, &[nh]);
            let fn_idx = builder
                .inst_results(call_r)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, -1));
            let id = declare_runtime(state, "syx_jit_make_closure", 10, |s| {
                &mut s.make_closure_id
            })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let cap_v = builder.ins().iconst(types::I32, i64::from(cap));
            let call = builder.ins().call(
                fref,
                &[
                    fn_idx, cap_v, caps[0], caps[1], caps[2], caps[3], caps[4], caps[5], caps[6],
                    caps[7],
                ],
            );
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::CallClosure(argc) => {
            // Stack: [...below, args, closure]. Pop only this call's arguments so
            // values underneath (for example the array passed to `append`) stay.
            let argc = *argc;
            if stack.len() < argc as usize + 1 {
                return Err(jit_error_at(
                    "UnsupportedMirOp(CallClosure_empty_stack)",
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            if argc > JIT_MAX_ARITY {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(CallClosure_arity>{argc})"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let closure_h = pop(builder, stack);
            let mut args = Vec::with_capacity(argc as usize);
            for _ in 0..argc {
                args.push(pop(builder, stack));
            }
            args.reverse();
            while args.len() < 8 {
                args.push(builder.ins().iconst(types::I32, 0));
            }
            let id = declare_runtime(state, "syx_jit_call_closure", 10, |s| {
                &mut s.call_closure_id
            })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let argc_v = builder.ins().iconst(types::I32, i64::from(argc));
            let call = builder.ins().call(
                fref,
                &[
                    closure_h, argc_v, args[0], args[1], args[2], args[3], args[4], args[5],
                    args[6], args[7],
                ],
            );
            let ret = builder
                .inst_results(call)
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
            // Consume-only like VM / mir-run — do not re-push (J44 if-expr join).
            let print_i32 = declare_runtime(state, "syx_jit_print_i32", 1, |s| &mut s.print_id)?;
            let fref = state
                .module
                .declare_func_in_func(print_i32, &mut builder.func);
            builder.ins().call(fref, &[v]);
        }
        MirOp::LoadGlobal(slot) => {
            let sp = declare_runtime(state, "syx_jit_safepoint", 0, |s| &mut s.safepoint_id)?;
            let fref = state.module.declare_func_in_func(sp, &mut builder.func);
            builder.ins().call(fref, &[]);
            // J48: pass globals generation so IPA cannot forward a pre-Call constant.
            let gen_id = state
                .module
                .declare_function("syx_jit_globals_gen", Linkage::Import, &signature_for(0))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare globals_gen: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let gen_fref = state.module.declare_func_in_func(gen_id, &mut builder.func);
            let gen_call = builder.ins().call(gen_fref, &[]);
            let gen_v = builder
                .inst_results(gen_call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            let id = declare_runtime(state, "syx_jit_load_global", 2, |s| &mut s.load_global_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let slot_v = builder.ins().iconst(types::I32, i64::from(*slot));
            let call = builder.ins().call(fref, &[slot_v, gen_v]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::StoreGlobal(slot) => {
            let v = pop(builder, stack);
            let id = declare_runtime(state, "syx_jit_store_global", 2, |s| &mut s.store_global_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let slot_v = builder.ins().iconst(types::I32, i64::from(*slot));
            builder.ins().call(fref, &[slot_v, v]);
        }
        MirOp::CallHost(host_id) => {
            let pop_n = callhost_pop_count(*host_id, stack.len());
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
            // J45: pass call-site argc so varargs random does not confuse pad-0 with max=0.
            let id = declare_runtime(state, "syx_jit_call_host", 6, |s| &mut s.call_host_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let hid = builder.ins().iconst(types::I32, i64::from(*host_id));
            let argc = builder.ins().iconst(types::I32, i64::from(pop_n));
            let call = builder
                .ins()
                .call(fref, &[hid, argc, args[0], args[1], args[2], args[3]]);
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
            let id = declare_runtime(state, "syx_jit_concat_str", 2, |s| &mut s.concat_str_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[a, b]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ArrayBuild(n) => {
            let n = *n;
            // J51: ArrayBuild ≤16 (was ≤8).
            if n > 16 {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(ArrayBuild({n}))"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let mut elems = Vec::with_capacity(n as usize);
            for _ in 0..n {
                elems.push(pop(builder, stack));
            }
            elems.reverse();
            while elems.len() < 16 {
                elems.push(builder.ins().iconst(types::I32, 0));
            }
            let id = declare_runtime(state, "syx_jit_array_build", 17, |s| &mut s.array_build_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let nv = builder.ins().iconst(types::I32, i64::from(n));
            let mut args = Vec::with_capacity(17);
            args.push(nv);
            args.extend_from_slice(&elems[..16]);
            let call = builder.ins().call(fref, &args);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ArrayGet => {
            let idx = pop(builder, stack);
            let arr = pop(builder, stack);
            let id = state
                .module
                .declare_function("syx_jit_array_get", Linkage::Import, &signature_for(2))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare array_get: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[arr, idx]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ArraySet => {
            let val = pop(builder, stack);
            let idx = pop(builder, stack);
            let arr = pop(builder, stack);
            let id = state
                .module
                .declare_function("syx_jit_array_set", Linkage::Import, &signature_for(3))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare array_set: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[arr, idx, val]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::DictBuild(n) => {
            let n = *n;
            // J51: DictBuild ≤16 (32 flat k/v slots).
            if n > 16 {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(DictBuild({n}))"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            // Stack: … k0, v0, k1, v1, … (pairs); pop 2n then restore order.
            let mut pairs = Vec::with_capacity((n as usize) * 2);
            for _ in 0..(n * 2) {
                pairs.push(pop(builder, stack));
            }
            pairs.reverse();
            while pairs.len() < 32 {
                pairs.push(builder.ins().iconst(types::I32, 0));
            }
            let id = declare_runtime(state, "syx_jit_dict_build", 33, |s| &mut s.dict_build_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let nv = builder.ins().iconst(types::I32, i64::from(n));
            let mut args = Vec::with_capacity(33);
            args.push(nv);
            args.extend_from_slice(&pairs[..32]);
            let call = builder.ins().call(fref, &args);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::SetBuild(n) => {
            let n = *n;
            // J51: SetBuild ≤16 (was ≤8).
            if n > 16 {
                return Err(jit_error_at(
                    format!("UnsupportedMirOp(SetBuild({n}))"),
                    None,
                    Span::DUMMY,
                    "J001",
                ));
            }
            let mut elems = Vec::with_capacity(n as usize);
            for _ in 0..n {
                elems.push(pop(builder, stack));
            }
            elems.reverse();
            while elems.len() < 16 {
                elems.push(builder.ins().iconst(types::I32, 0));
            }
            let id = declare_runtime(state, "syx_jit_set_build", 17, |s| &mut s.set_build_id)?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let nv = builder.ins().iconst(types::I32, i64::from(n));
            let mut args = Vec::with_capacity(17);
            args.push(nv);
            args.extend_from_slice(&elems[..16]);
            let call = builder.ins().call(fref, &args);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ObjectGet | MirOp::FieldGet => {
            let key = pop(builder, stack);
            let obj = pop(builder, stack);
            let id = state
                .module
                .declare_function("syx_jit_object_get", Linkage::Import, &signature_for(2))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare object_get: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[obj, key]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::ObjectSet => {
            // Match VM Instruction::ObjectSet: pop key, then val, then obj.
            let key = pop(builder, stack);
            let val = pop(builder, stack);
            let obj = pop(builder, stack);
            let id = state
                .module
                .declare_function("syx_jit_object_set", Linkage::Import, &signature_for(3))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare object_set: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[obj, key, val]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::MakeIterator => {
            let arr = pop(builder, stack);
            let id = state
                .module
                .declare_function("syx_jit_make_iter", Linkage::Import, &signature_for(1))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare make_iter: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[arr]);
            let ret = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(ret);
        }
        MirOp::IteratorNext => {
            // J13 multi-value stack ABI: push [updated_iter, elem, bool] always
            // (exhausted → bool=0; iter/elem slots cleared). Matches MIR for-in +
            // JumpIfFalse; StoreLocal(elem/iter) sit on the true continuation.
            let itr = pop(builder, stack);
            let id = state
                .module
                .declare_function("syx_jit_iter_next", Linkage::Import, &signature_for(1))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare iter_next: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref = state.module.declare_func_in_func(id, &mut builder.func);
            let call = builder.ins().call(fref, &[itr]);
            let bool_v = builder
                .inst_results(call)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            let id_iter = state
                .module
                .declare_function("syx_jit_iter_next_iter", Linkage::Import, &signature_for(0))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare iter_next_iter: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref_iter = state
                .module
                .declare_func_in_func(id_iter, &mut builder.func);
            let call_iter = builder.ins().call(fref_iter, &[]);
            let iter_v = builder
                .inst_results(call_iter)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            let id_elem = state
                .module
                .declare_function("syx_jit_iter_next_elem", Linkage::Import, &signature_for(0))
                .map_err(|e| {
                    jit_error_at(
                        format!("JIT declare iter_next_elem: {e}"),
                        None,
                        Span::DUMMY,
                        "J001",
                    )
                })?;
            let fref_elem = state
                .module
                .declare_func_in_func(id_elem, &mut builder.func);
            let call_elem = builder.ins().call(fref_elem, &[]);
            let elem_v = builder
                .inst_results(call_elem)
                .first()
                .copied()
                .unwrap_or_else(|| builder.ins().iconst(types::I32, 0));
            stack.push(iter_v);
            stack.push(elem_v);
            stack.push(bool_v);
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
                f(args[0], args[1], args[2], args[3], args[4], args[5])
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

/// UTF-8 for a live string-table handle.
///
/// `STR_TAG` is bit 30. A negative `Int` is sign-extended, so that bit is set
/// on every negative value; those are not strings.
fn lookup_str_handle(v: i32) -> Option<String> {
    if v <= 0 || (v & STR_TAG) == 0 {
        return None;
    }
    let raw = (v & !STR_TAG) as u32 as usize;
    JIT_STRINGS.lock().ok().and_then(|t| t.get(raw).cloned())
}

static JIT_PRINT_OBSERVER: Mutex<Option<fn(&str)>> = Mutex::new(None);

/// VM registers this so product-default JIT `print` fills embed capture buffers.
pub fn register_jit_print_observer(f: fn(&str)) {
    if let Ok(mut g) = JIT_PRINT_OBSERVER.lock() {
        *g = Some(f);
    }
}

fn record_jit_print(line: &str) {
    JIT_PRINT_LOG.with(|log| {
        if let Some(buf) = log.borrow_mut().as_mut() {
            buf.push(line.to_string());
        }
    });
    if let Ok(g) = JIT_PRINT_OBSERVER.lock() {
        if let Some(observer) = *g {
            observer(line);
        }
    }
}

fn format_jit_print(v: i32) -> String {
    if v & STR_TAG != 0 {
        let raw = (v & !STR_TAG) as u32 as usize;
        if let Ok(t) = JIT_STRINGS.lock() {
            if let Some(s) = t.get(raw) {
                return s.clone();
            }
        }
    }
    if v == NIL_TAG {
        return "nil".to_string();
    }
    if is_bool_handle(v) {
        return if v & 1 != 0 {
            "true".to_string()
        } else {
            "false".to_string()
        };
    }
    if v & ARR_TAG != 0 {
        let raw = (v & !ARR_TAG) as u32 as usize;
        // Copy out before formatting so nested arrays do not re-lock.
        let elems = JIT_ARRAYS.lock().ok().and_then(|t| t.get(raw).cloned());
        if let Some(elems) = elems {
            let parts: Vec<String> = elems.into_iter().map(format_jit_print).collect();
            return format!("[{}]", parts.join(", "));
        }
    }
    format!("{v}")
}

extern "C" fn syx_jit_narrow_check(v: i32, to_kind: i32) -> i32 {
    if jit_host_aborted() {
        return v;
    }
    use syx_stdlib::{int_range, resolve_alias, type_name, NumericKind};
    let Some(kind) = NumericKind::from_byte(to_kind as u8).map(resolve_alias) else {
        return v;
    };
    if let Some((lo, hi)) = int_range(kind) {
        let n = i128::from(v);
        if n < lo || n > hi {
            set_jit_narrow_err(jit_error_at(
                format!("numeric value {n} out of range for {}", type_name(kind)),
                None,
                Span::DUMMY,
                "R003",
            ));
            // Stop later Print / CallClosure the same way S024 stops host work.
            set_jit_host_abort(true);
        }
    }
    v
}

extern "C" fn syx_jit_print_i32(v: i32) -> i32 {
    if jit_host_aborted() {
        return v;
    }
    // Match VM `Instruction::Print` → println! (trailing newline).
    if v & VAL_TAG != 0 && v & ARR_TAG == 0 {
        if let Some(out) = with_heap_bridge(|b| (b.print_value)(v)) {
            return out;
        }
    }
    let text = format_jit_print(v);
    record_jit_print(&text);
    println!("{text}");
    v
}

extern "C" fn syx_jit_print_str(handle: i32) -> i32 {
    // Kept for symbol ABI; print_i32 also accepts tagged handles.
    syx_jit_print_i32(handle | STR_TAG)
}

extern "C" fn syx_jit_globals_gen() -> i32 {
    JIT_GLOBALS_GEN.load(Ordering::SeqCst) as i32
}

extern "C" fn syx_jit_load_global(slot: i32, _gen: i32) -> i32 {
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
    drop(g);
    JIT_GLOBALS_GEN.fetch_add(1, Ordering::SeqCst);
    // J48: also publish into the live VM globals so interpret/LoadGlobal after
    // opaque CallNamed sees scope-exit StoreGlobal without relying on write_back timing.
    publish_global_to_active_vm(idx, value);
    0
}

extern "C" fn syx_jit_resolve_fn_index(name_handle: i32) -> i32 {
    let name = if let Some(s) = resolve_str_handle_pub(name_handle) {
        s
    } else if name_handle & STR_TAG != 0 {
        return -1;
    } else {
        // intern_string returns tagged handle; also accept raw index into JIT_STRINGS.
        return -1;
    };
    resolve_fn_index(&name)
}

extern "C" fn syx_jit_call_named(
    name_handle: i32,
    argc: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
) -> i32 {
    let name = if let Some(s) = resolve_str_handle_pub(name_handle) {
        s
    } else {
        return NIL_TAG;
    };
    let flat = [a0, a1, a2, a3, a4, a5, a6, a7];
    let take = argc.clamp(0, 8) as usize;
    let args = &flat[..take];
    let entry = {
        let Ok(guard) = jit_state_lock().lock() else {
            return NIL_TAG;
        };
        guard.as_ref().and_then(|s| s.entries.get(&name).cloned())
    };
    if let Some(entry) = entry {
        if let Ok(v) = invoke_native(&entry, args) {
            return v;
        }
    }
    // Fall back to CallIndirect-style VM bridge via resolved fn index.
    let idx = resolve_fn_index(&name);
    if idx >= 0 {
        return dispatch_call_indirect(idx as u32, args);
    }
    NIL_TAG
}

extern "C" fn syx_jit_call_indirect(
    fn_idx: i32,
    argc: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
) -> i32 {
    let flat = [a0, a1, a2, a3, a4, a5, a6, a7];
    let take = argc.clamp(0, 8) as usize;
    let slice = &flat[..take];
    let f = CALL_INDIRECT_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(fn_idx as u32, take as u32, slice);
    }
    0
}

extern "C" fn syx_jit_call_witness(
    method_idx: i32,
    argc: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
) -> i32 {
    let flat = [a0, a1, a2, a3, a4, a5, a6, a7];
    let take = argc.clamp(0, 8) as usize;
    let slice = &flat[..take];
    let f = CALL_WITNESS_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(method_idx as u32, take as u32, slice);
    }
    // Fall back to CallIndirect bridge (same invoke semantics).
    let f = CALL_INDIRECT_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(method_idx as u32, take as u32, slice);
    }
    NIL_TAG
}

extern "C" fn syx_jit_call_super(
    fn_idx: i32,
    argc: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
) -> i32 {
    let flat = [a0, a1, a2, a3, a4, a5, a6, a7];
    let take = argc.clamp(0, 8) as usize;
    let slice = &flat[..take];
    let f = CALL_SUPER_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(fn_idx as u32, take as u32, slice);
    }
    NIL_TAG
}

extern "C" fn syx_jit_value_eq(left: i32, right: i32) -> i32 {
    let f = VALUE_EQ_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        // Bridge returns 0/1; re-tag as Bool for thin-ABI ValueEq results.
        return bool_to_jit_i32(f(left, right) != 0);
    }
    bool_to_jit_i32(false)
}

extern "C" fn syx_jit_ref_eq(left: i32, right: i32) -> i32 {
    let f = REF_EQ_BRIDGE.lock().ok().and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return bool_to_jit_i32(f(left, right) != 0);
    }
    bool_to_jit_i32(false)
}

extern "C" fn syx_jit_arr_sorted(arr: i32) -> i32 {
    let f = ARR_SORTED_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(arr);
    }
    arr
}

extern "C" fn syx_jit_arr_sorted_by(arr: i32, closure: i32) -> i32 {
    let f = ARR_SORTED_BY_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(arr, closure);
    }
    syx_jit_arr_sorted(arr)
}

extern "C" fn syx_jit_make_closure(
    fn_idx: i32,
    cap: i32,
    c0: i32,
    c1: i32,
    c2: i32,
    c3: i32,
    c4: i32,
    c5: i32,
    c6: i32,
    c7: i32,
) -> i32 {
    let flat = [c0, c1, c2, c3, c4, c5, c6, c7];
    let take = cap.clamp(0, 8) as usize;
    let slice = &flat[..take];
    let f = MAKE_CLOSURE_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(fn_idx as u32, take as u32, slice);
    }
    NIL_TAG
}

extern "C" fn syx_jit_call_closure(
    closure_h: i32,
    argc: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
) -> i32 {
    let flat = [a0, a1, a2, a3, a4, a5, a6, a7];
    let take = argc.clamp(0, 8) as usize;
    let slice = &flat[..take];
    if jit_host_aborted() {
        return NIL_TAG;
    }
    let f = CALL_CLOSURE_BRIDGE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(closure_h, take as u32, slice);
    }
    NIL_TAG
}

extern "C" fn syx_jit_call_host(
    host_id: i32,
    argc: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
) -> i32 {
    let args = [a0, a1, a2, a3];
    let pop_n = (argc as u32).min(4);
    let slice = &args[..pop_n as usize];
    // Copy bridge out before invoke — HOF CallHost → execute_closure →
    // WasmVM::default → ensure_jit_host_bridge must not re-enter HOST_BRIDGE (J41).
    let f = HOST_BRIDGE.lock().ok().and_then(|g| g.as_ref().copied());
    if let Some(f) = f {
        return f(host_id as u32, slice);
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

extern "C" fn syx_jit_array_build(
    n: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
    a11: i32,
    a12: i32,
    a13: i32,
    a14: i32,
    a15: i32,
) -> i32 {
    let elems = [
        a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15,
    ];
    // Prefer the VM heap so Array properties keep HeapSlot identity for append write-back.
    if let Some(h) = with_heap_bridge(|b| {
        (b.array_build)(
            n, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15,
        )
    }) {
        return h;
    }
    let take = n.clamp(0, 16) as usize;
    let Ok(mut table) = JIT_ARRAYS.lock() else {
        return 0;
    };
    let h = table.len() as i32;
    table.push(elems[..take].to_vec());
    h | ARR_TAG
}

extern "C" fn syx_jit_array_get(arr: i32, idx: i32) -> i32 {
    if arr & ARR_TAG != 0 {
        let raw = (arr & !ARR_TAG) as u32 as usize;
        return JIT_ARRAYS
            .lock()
            .ok()
            .and_then(|t| t.get(raw).and_then(|a| a.get(idx as usize).copied()))
            .unwrap_or(0);
    }
    // J41: VAL_TAG Array (Process.args, String.split, …) via VM heap bridge.
    if let Some(v) = with_heap_bridge(|b| (b.array_get)(arr, idx)) {
        return v;
    }
    0
}

extern "C" fn syx_jit_array_set(arr: i32, idx: i32, val: i32) -> i32 {
    if arr & ARR_TAG != 0 {
        let raw = (arr & !ARR_TAG) as u32 as usize;
        if let Ok(mut t) = JIT_ARRAYS.lock() {
            if let Some(a) = t.get_mut(raw) {
                let i = idx as usize;
                if a.len() <= i {
                    a.resize(i + 1, 0);
                }
                a[i] = val;
            }
        }
        return arr;
    }
    if let Some(v) = with_heap_bridge(|b| (b.array_set)(arr, idx, val)) {
        return v;
    }
    arr
}

fn object_get_local(obj: i32, key: i32) -> i32 {
    if obj & OBJ_TAG == 0 {
        return 0;
    }
    let key_s = if key & STR_TAG != 0 {
        resolve_str_handle(key)
    } else {
        key.to_string()
    };
    let raw = (obj & !OBJ_TAG) as u32 as usize;
    JIT_OBJECTS
        .lock()
        .ok()
        .and_then(|t| t.get(raw).and_then(|m| m.get(&key_s).copied()))
        .unwrap_or(0)
}

fn object_set_local(obj: i32, key: i32, val: i32) -> i32 {
    let key_s = if key & STR_TAG != 0 {
        resolve_str_handle(key)
    } else {
        key.to_string()
    };
    let Ok(mut table) = JIT_OBJECTS.lock() else {
        return 0;
    };
    let handle = if obj & OBJ_TAG != 0 {
        (obj & !OBJ_TAG) as u32 as usize
    } else {
        let h = table.len();
        table.push(std::collections::HashMap::new());
        h
    };
    if handle >= table.len() {
        table.resize(handle + 1, std::collections::HashMap::new());
    }
    table[handle].insert(key_s, val);
    (handle as i32) | OBJ_TAG
}

/// Copy bridge entry then drop the mutex — callbacks may re-enter ObjectGet/Set
/// / CallIndirect (Witness IteratorNext) and must not deadlock on HEAP_BRIDGE.
fn with_heap_bridge<R>(f: impl FnOnce(HeapBridge) -> R) -> Option<R> {
    let b = HEAP_BRIDGE.lock().ok().and_then(|g| *g)?;
    Some(f(b))
}

extern "C" fn syx_jit_object_get(obj: i32, key: i32) -> i32 {
    if let Some(v) = with_heap_bridge(|b| (b.object_get)(obj, key)) {
        return v;
    }
    object_get_local(obj, key)
}

extern "C" fn syx_jit_object_set(obj: i32, key: i32, val: i32) -> i32 {
    if let Some(v) = with_heap_bridge(|b| (b.object_set)(obj, key, val)) {
        return v;
    }
    object_set_local(obj, key, val)
}

extern "C" fn syx_jit_dict_build(
    n: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
    a11: i32,
    a12: i32,
    a13: i32,
    a14: i32,
    a15: i32,
    a16: i32,
    a17: i32,
    a18: i32,
    a19: i32,
    a20: i32,
    a21: i32,
    a22: i32,
    a23: i32,
    a24: i32,
    a25: i32,
    a26: i32,
    a27: i32,
    a28: i32,
    a29: i32,
    a30: i32,
    a31: i32,
) -> i32 {
    with_heap_bridge(|b| {
        (b.dict_build)(
            n, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18,
            a19, a20, a21, a22, a23, a24, a25, a26, a27, a28, a29, a30, a31,
        )
    })
    .unwrap_or(0)
}

extern "C" fn syx_jit_set_build(
    n: i32,
    e0: i32,
    e1: i32,
    e2: i32,
    e3: i32,
    e4: i32,
    e5: i32,
    e6: i32,
    e7: i32,
    e8: i32,
    e9: i32,
    e10: i32,
    e11: i32,
    e12: i32,
    e13: i32,
    e14: i32,
    e15: i32,
) -> i32 {
    with_heap_bridge(|b| {
        (b.set_build)(
            n, e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15,
        )
    })
    .unwrap_or(0)
}

extern "C" fn syx_jit_make_iter(arr: i32) -> i32 {
    if let Some(v) = with_heap_bridge(|b| (b.make_iterator)(arr)) {
        return v;
    }
    let Ok(mut t) = JIT_ITERS.lock() else {
        return 0;
    };
    let h = t.len() as i32;
    t.push((arr, 0));
    h | ITR_TAG
}

extern "C" fn syx_jit_iter_next(itr: i32) -> i32 {
    if let Some(v) = with_heap_bridge(|b| (b.iterator_next)(itr)) {
        return v;
    }
    // Thin fallback (no bridge): set slots + return bool for multi-value emit.
    store_iter_next_slots(0, 0);
    if itr & ITR_TAG == 0 {
        return 0;
    }
    let raw = (itr & !ITR_TAG) as u32 as usize;
    let Ok(mut iters) = JIT_ITERS.lock() else {
        return 0;
    };
    let Some((arr, idx)) = iters.get_mut(raw) else {
        return 0;
    };
    if *arr & ARR_TAG == 0 {
        return 0;
    }
    let araw = (*arr & !ARR_TAG) as u32 as usize;
    let Ok(arrays) = JIT_ARRAYS.lock() else {
        return 0;
    };
    let Some(a) = arrays.get(araw) else {
        return 0;
    };
    if *idx >= a.len() {
        return 0;
    }
    let v = a[*idx];
    *idx += 1;
    let new_itr = (raw as i32) | ITR_TAG;
    store_iter_next_slots(new_itr, v);
    1
}

extern "C" fn syx_jit_iter_next_iter() -> i32 {
    ITER_NEXT_ITER.load(Ordering::SeqCst)
}

extern "C" fn syx_jit_iter_next_elem() -> i32 {
    ITER_NEXT_ELEM.load(Ordering::SeqCst)
}

/// J48: imported clobber for LoadGlobal/StoreGlobal across in-module Calls.
extern "C" fn syx_jit_globals_fence() -> i32 {
    // Touch the globals mutex so native IPA cannot treat StoreGlobal as invisible.
    let _ = JIT_GLOBALS.lock().map(|g| g.len());
    0
}

extern "C" fn syx_jit_safepoint() -> i32 {
    // J2: GC/endpoint hook placeholder (VM may invalidate_jit_cache externally).
    let _ = syx_jit_globals_fence();
    0
}

fn coerce_to_str_handle(v: i32) -> i32 {
    if lookup_str_handle(v).is_some() {
        return v;
    }
    // Sign-extended negatives have every tag bit set. Only a non-negative
    // `VAL_TAG` handle is a heap value.
    if v > 0 && v & VAL_TAG != 0 {
        if let Some(out) = with_heap_bridge(|b| (b.value_to_str)(v)) {
            return out;
        }
    }
    if v == NIL_TAG {
        return intern_string("nil".into());
    }
    if is_bool_handle(v) {
        return intern_string(if v & 1 != 0 {
            "true".into()
        } else {
            "false".into()
        });
    }
    intern_string(v.to_string())
}

extern "C" fn syx_jit_to_str(v: i32) -> i32 {
    coerce_to_str_handle(v)
}

extern "C" fn syx_jit_concat_str(a: i32, b: i32) -> i32 {
    let a = coerce_to_str_handle(a);
    let b = coerce_to_str_handle(b);
    let left = lookup_str_handle(a).unwrap_or_else(|| a.to_string());
    let right = lookup_str_handle(b).unwrap_or_else(|| b.to_string());
    intern_string(format!("{left}{right}"))
}

/// Relational compare. Both live string handles → lexicographic UTF-8
/// (`"b" > "a"`). Otherwise signed i32, matching the previous icmp.
/// `op`: 0 `<`, 1 `<=`, 2 `>`, 3 `>=`. Returns a Bool thin-ABI handle.
extern "C" fn syx_jit_rel_cmp(op: i32, a: i32, b: i32) -> i32 {
    let bit = if let (Some(sa), Some(sb)) = (lookup_str_handle(a), lookup_str_handle(b)) {
        let ord = sa.as_str().cmp(sb.as_str());
        match op {
            0 => ord.is_lt(),
            1 => ord.is_le(),
            2 => ord.is_gt(),
            3 => ord.is_ge(),
            _ => false,
        }
    } else {
        match op {
            0 => a < b,
            1 => a <= b,
            2 => a > b,
            3 => a >= b,
            _ => false,
        }
    };
    bool_to_jit_i32(bit)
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
        clear_heap_bridge();
        clear_call_indirect_bridge();
        clear_call_witness_bridge();
        clear_call_super_bridge();
        clear_value_eq_bridge();
        clear_make_closure_bridge();
        clear_call_closure_bridge();
        clear_fn_index_table();
        clear_host_names();
        if let Ok(mut g) = JIT_GLOBALS.lock() {
            g.clear();
        }
        if let Ok(mut s) = JIT_STRINGS.lock() {
            s.clear();
        }
        if let Ok(mut a) = JIT_ARRAYS.lock() {
            a.clear();
        }
        if let Ok(mut o) = JIT_OBJECTS.lock() {
            o.clear();
        }
        if let Ok(mut i) = JIT_ITERS.lock() {
            i.clear();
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
            let idx = syx_stdlib::host_fn_index(syx_stdlib::HostFnId::TimeNowMs);
            set_host_names(&[syx_stdlib::host_fn_name_for_index(idx)
                .unwrap_or("__syx_time_now_ms")
                .to_string()]);
            let module = MirModule {
                functions: vec![flat_fn(
                    "host_main",
                    vec![MirOp::CallHost(0), MirOp::Return],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "host_main").expect("CallHost compile");
            let got = invoke_native(&entry, &[]).expect("CallHost invoke");
            assert!(
                got > 0,
                "expected positive epoch ms from bridge/builtin, got {got}"
            );
        });
    }

    #[test]
    fn callhost_non_int_refuses() {
        with_jit_test(|| {
            register_host_bridge(|_id, args| args.first().copied().unwrap_or(0));
            // J50: FileRead is allowlisted; HttpGet → HTTPResponse still fail-closed.
            let idx = syx_stdlib::host_fn_index(syx_stdlib::HostFnId::HttpGet);
            set_host_names(&[syx_stdlib::host_fn_name_for_index(idx)
                .unwrap_or("__syx_http_get")
                .to_string()]);
            let module = MirModule {
                functions: vec![flat_fn("bad_host", vec![MirOp::CallHost(0), MirOp::Return])],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "bad_host").expect_err("non-Int CallHost");
            assert!(
                err.to_string().contains("CallHost_non_int")
                    || err.to_string().contains("CallHost_no_bridge"),
                "{err}"
            );
        });
    }

    #[test]
    fn constnumeric_float_refuses() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "f_main",
                    vec![
                        MirOp::ConstNumeric {
                            kind: syx_stdlib::NumericKind::F64.to_byte(),
                            bits: 0,
                        },
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "f_main").expect_err("float ConstNumeric");
            assert!(err.to_string().contains("ConstNumeric_non_i32"), "{err}");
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

    fn invoke_ops(name: &str, ops: Vec<MirOp>) -> i32 {
        let module = MirModule {
            functions: vec![flat_fn(name, ops)],
            ..Default::default()
        };
        let entry = compile_hot_function(&module, name).expect("compile");
        invoke_native(&entry, &[]).expect("invoke")
    }

    #[test]
    fn string_rel_cmp_uses_utf8_not_intern_order() {
        with_jit_test(|| {
            let kind = syx_stdlib::PLATFORM_INT.to_byte();
            let gt = |lhs: &str, rhs: &str, name: &str| {
                invoke_ops(
                    name,
                    vec![
                        MirOp::ConstStr(lhs.into()),
                        MirOp::ConstStr(rhs.into()),
                        MirOp::Gt { kind },
                        MirOp::Return,
                    ],
                )
            };
            assert_eq!(gt("b", "a", "b_gt_a"), bool_to_jit_i32(true));
            assert_eq!(gt("a", "b", "a_gt_b"), bool_to_jit_i32(false));
            let lt = invoke_ops(
                "b_lt_a",
                vec![
                    MirOp::ConstStr("b".into()),
                    MirOp::ConstStr("a".into()),
                    MirOp::Lt { kind },
                    MirOp::Return,
                ],
            );
            assert_eq!(lt, bool_to_jit_i32(false));
            let ge = invoke_ops(
                "b_ge_a",
                vec![
                    MirOp::ConstStr("b".into()),
                    MirOp::ConstStr("a".into()),
                    MirOp::Ge { kind },
                    MirOp::Return,
                ],
            );
            assert_eq!(ge, bool_to_jit_i32(true));
            // Same text, later intern index: `>=` must not follow handle order.
            let ge_eq = invoke_ops(
                "a_ge_a",
                vec![
                    MirOp::ConstStr("a".into()),
                    MirOp::ConstStr("a".into()),
                    MirOp::Ge { kind },
                    MirOp::Return,
                ],
            );
            assert_eq!(ge_eq, bool_to_jit_i32(true));
            // Negatives still use signed icmp (bit 30 is set, but they are Ints).
            let neg = invoke_ops(
                "neg_gt",
                vec![
                    MirOp::ConstI32(-1),
                    MirOp::ConstI32(-2),
                    MirOp::Gt { kind },
                    MirOp::Return,
                ],
            );
            assert_eq!(neg, bool_to_jit_i32(true));
        });
    }

    #[test]
    fn neg_int_interpolation_keeps_minus() {
        with_jit_test(|| {
            let kind = syx_stdlib::PLATFORM_INT.to_byte();
            let got = invoke_ops(
                "neg_interp",
                vec![
                    MirOp::ConstStr("neg=".into()),
                    MirOp::ConstI32(13),
                    MirOp::Neg { kind },
                    MirOp::ToStr,
                    MirOp::ConcatStr,
                    MirOp::Return,
                ],
            );
            match materialize_native_result(got) {
                NativeResult::Str(s) => assert_eq!(s, "neg=-13"),
                other => panic!("expected string, got {other:?}"),
            }
        });
    }

    #[test]
    fn arraybuild_compiles_and_materializes() {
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
            let entry = compile_hot_function(&module, "arr_main").expect("ArrayBuild");
            let got = invoke_native(&entry, &[]).expect("invoke");
            assert_ne!(got & ARR_TAG, 0, "expected array handle");
            match materialize_native_result(got) {
                NativeResult::Array(v) => assert_eq!(v, vec![1, 2]),
                other => panic!("expected Array, got {other:?}"),
            }
        });
    }

    #[test]
    fn dictbuild_refuses_with_observable_reason() {
        with_jit_test(|| {
            // J51: ≤16 allowed with heap; >16 still refuses (no heap → also refuse ≤16).
            let module = MirModule {
                functions: vec![flat_fn(
                    "dict_main",
                    vec![
                        MirOp::ConstI32(1),
                        MirOp::ConstI32(2),
                        MirOp::DictBuild(17),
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
    fn setbuild_refuses_without_heap_bridge() {
        with_jit_test(|| {
            clear_heap_bridge();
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

    #[test]
    fn constnumeric_oversized_int_refuses() {
        with_jit_test(|| {
            let module = MirModule {
                functions: vec![flat_fn(
                    "big",
                    vec![
                        MirOp::ConstNumeric {
                            kind: syx_stdlib::NumericKind::Int.to_byte(),
                            bits: (i64::from(i32::MAX) + 1) as u64,
                        },
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "big").expect_err("oversized Int");
            assert!(err.to_string().contains("ConstNumeric_non_i32"), "{err}");
        });
    }

    #[test]
    fn callhost_no_bridge_refuses_non_builtin() {
        with_jit_test(|| {
            // Absolute FileOpen is Int-returning but not a time builtin → needs bridge.
            clear_host_bridge();
            clear_host_names();
            let module = MirModule {
                functions: vec![flat_fn(
                    "nobridge",
                    vec![
                        MirOp::CallHost(syx_stdlib::HostFnId::FileOpen as u32),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "nobridge").expect_err("no bridge");
            assert!(
                err.to_string().contains("CallHost_no_bridge")
                    || err.to_string().contains("CallHost_non_int"),
                "{err}"
            );
        });
    }

    #[test]
    fn object_get_deopts_without_vm_heap_bridge() {
        with_jit_test(|| {
            clear_heap_bridge();
            let module = MirModule {
                functions: vec![flat_fn(
                    "obj_main",
                    vec![
                        MirOp::ConstI32(0),
                        MirOp::ConstStr("n".into()),
                        MirOp::ObjectGet,
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "obj_main").expect_err("ObjectGet");
            assert!(err.to_string().contains("ObjectGet_needs_vm_heap"), "{err}");
        });
    }

    #[test]
    fn object_get_compiles_with_heap_bridge() {
        with_jit_test(|| {
            register_heap_bridge(HeapBridge {
                object_get: object_get_local,
                object_set: object_set_local,
                dict_build: |_,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _| 0,
                set_build: |_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _| 0,
                make_iterator: |h| h,
                iterator_next: |_| {
                    store_iter_next_slots(0, 0);
                    0
                },
                print_value: |h| {
                    println!("{h}");
                    h
                },
                value_to_str: |h| intern_string(h.to_string()),
                array_get: |_, _| 0,
                array_set: |a, _, _| a,
                array_build: |_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _| 0,
            });
            let module = MirModule {
                functions: vec![flat_fn(
                    "obj_main",
                    vec![
                        // Stack for ObjectSet: obj, val, key (key on top; VM order).
                        MirOp::ConstI32(0),
                        MirOp::ConstI32(42),
                        MirOp::ConstStr("n".into()),
                        MirOp::ObjectSet,
                        MirOp::ConstStr("n".into()),
                        MirOp::ObjectGet,
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "obj_main").expect("ObjectGet with bridge");
            assert_eq!(invoke_native(&entry, &[]).unwrap(), 42);
        });
    }

    #[test]
    fn make_iterator_deopts_until_vm_heap_bridge() {
        with_jit_test(|| {
            clear_heap_bridge();
            let module = MirModule {
                functions: vec![flat_fn(
                    "iter_main",
                    vec![
                        MirOp::ConstI32(7),
                        MirOp::ArrayBuild(1),
                        MirOp::MakeIterator,
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "iter_main").expect_err("MakeIterator");
            assert!(
                err.to_string().contains("MakeIterator_needs_vm_heap"),
                "{err}"
            );
        });
    }

    #[test]
    fn make_iterator_compiles_with_heap_bridge() {
        with_jit_test(|| {
            register_heap_bridge(HeapBridge {
                object_get: object_get_local,
                object_set: object_set_local,
                dict_build: |_,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _,
                             _| 0,
                set_build: |_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _| 0,
                make_iterator: |h| {
                    // Echo handle as fake iterator for compile smoke.
                    h | ITR_TAG
                },
                iterator_next: |_| {
                    store_iter_next_slots(0, 0);
                    0
                },
                print_value: |h| h,
                value_to_str: |h| intern_string(h.to_string()),
                array_get: |_, _| 0,
                array_set: |a, _, _| a,
                array_build: |_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _| 0,
            });
            let module = MirModule {
                functions: vec![flat_fn(
                    "iter_main",
                    vec![
                        MirOp::ConstI32(7),
                        MirOp::ArrayBuild(1),
                        MirOp::MakeIterator,
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let entry =
                compile_hot_function(&module, "iter_main").expect("MakeIterator with bridge");
            let _ = invoke_native(&entry, &[]).expect("invoke");
        });
    }

    #[test]
    fn object_set_get_trampoline_direct() {
        with_jit_test(|| {
            clear_heap_bridge();
            let obj = object_set_local(0, intern_string("n".into()), 42);
            assert_ne!(obj & OBJ_TAG, 0);
            let key = intern_string("n".into());
            assert_eq!(object_get_local(obj, key), 42);
        });
    }

    #[test]
    fn callindirect_deopts_without_bridge() {
        with_jit_test(|| {
            clear_call_indirect_bridge();
            let module = MirModule {
                functions: vec![flat_fn(
                    "ci_main",
                    vec![
                        MirOp::ConstI32(0),
                        MirOp::ConstI32(1),
                        MirOp::CallIndirect(1),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "ci_main").expect_err("CallIndirect");
            assert!(
                err.to_string().contains("CallIndirect_needs_vm_bridge"),
                "{err}"
            );
        });
    }

    #[test]
    fn callindirect_compiles_with_bridge() {
        with_jit_test(|| {
            register_call_indirect_bridge(|_fn_idx, _argc, args| {
                args.first().copied().unwrap_or(0) + 1
            });
            let module = MirModule {
                functions: vec![flat_fn(
                    "ci_main",
                    vec![
                        MirOp::ConstI32(41),
                        MirOp::ConstI32(0),
                        MirOp::CallIndirect(1),
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "ci_main").expect("CallIndirect");
            assert_eq!(invoke_native(&entry, &[]).unwrap(), 42);
        });
    }

    #[test]
    fn callwitness_deopts_without_bridge() {
        with_jit_test(|| {
            clear_call_witness_bridge();
            clear_call_indirect_bridge();
            let mut target = flat_fn("wit_target", vec![MirOp::LoadLocal(0), MirOp::Return]);
            target.param_count = 1;
            target.local_count = 1;
            let module = MirModule {
                functions: vec![
                    target,
                    flat_fn(
                        "cw_main",
                        vec![MirOp::ConstI32(41), MirOp::CallWitness(0, 0), MirOp::Return],
                    ),
                ],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "cw_main").expect_err("CallWitness");
            assert!(
                err.to_string().contains("CallWitness_needs_vm_bridge"),
                "{err}"
            );
        });
    }

    #[test]
    fn callwitness_compiles_with_bridge() {
        with_jit_test(|| {
            register_call_witness_bridge(|_method, _argc, args| {
                args.first().copied().unwrap_or(0) + 1
            });
            let mut target = flat_fn("wit_target", vec![MirOp::LoadLocal(0), MirOp::Return]);
            target.param_count = 1;
            target.local_count = 1;
            let module = MirModule {
                functions: vec![
                    target,
                    flat_fn(
                        "cw_main",
                        vec![MirOp::ConstI32(41), MirOp::CallWitness(0, 0), MirOp::Return],
                    ),
                ],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "cw_main").expect("CallWitness");
            assert_eq!(invoke_native(&entry, &[]).unwrap(), 42);
        });
    }

    #[test]
    fn callsuper_deopts_without_bridge() {
        with_jit_test(|| {
            clear_call_super_bridge();
            let mut target = flat_fn("Base_speak", vec![MirOp::ConstI32(1), MirOp::Return]);
            target.param_count = 1;
            target.local_count = 1;
            let module = MirModule {
                functions: vec![
                    target,
                    flat_fn(
                        "cs_main",
                        vec![
                            MirOp::ConstI32(0),
                            MirOp::CallSuper("Base_speak".into()),
                            MirOp::Return,
                        ],
                    ),
                ],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "cs_main").expect_err("CallSuper");
            assert!(
                err.to_string().contains("CallSuper_needs_vm_bridge"),
                "{err}"
            );
        });
    }

    #[test]
    fn callsuper_compiles_with_bridge() {
        with_jit_test(|| {
            set_fn_index_table(&[("Base_speak".into(), 0)]);
            register_call_super_bridge(|_fn_idx, _argc, args| {
                args.first().copied().unwrap_or(0) + 11
            });
            let mut target = flat_fn("Base_speak", vec![MirOp::LoadLocal(0), MirOp::Return]);
            target.param_count = 1;
            target.local_count = 1;
            let module = MirModule {
                functions: vec![
                    target,
                    flat_fn(
                        "cs_main",
                        vec![
                            MirOp::ConstI32(31),
                            MirOp::CallSuper("Base_speak".into()),
                            MirOp::Return,
                        ],
                    ),
                ],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "cs_main").expect("CallSuper");
            assert_eq!(invoke_native(&entry, &[]).unwrap(), 42);
        });
    }

    #[test]
    fn valueeq_deopts_without_bridge() {
        with_jit_test(|| {
            clear_value_eq_bridge();
            let module = MirModule {
                functions: vec![flat_fn(
                    "ve_main",
                    vec![
                        MirOp::ConstI32(1),
                        MirOp::ConstI32(1),
                        MirOp::ValueEq,
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let err = compile_hot_function(&module, "ve_main").expect_err("ValueEq");
            assert!(err.to_string().contains("ValueEq_needs_vm_bridge"), "{err}");
        });
    }

    #[test]
    fn valueeq_compiles_with_bridge() {
        with_jit_test(|| {
            register_value_eq_bridge(|a, b| i32::from(a == b));
            let module = MirModule {
                functions: vec![flat_fn(
                    "ve_main",
                    vec![
                        MirOp::ConstI32(21),
                        MirOp::ConstI32(21),
                        MirOp::ValueEq,
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "ve_main").expect("ValueEq");
            // ValueEq returns thin BOOL_TAG (not raw 0/1).
            assert_eq!(invoke_native(&entry, &[]).unwrap(), bool_to_jit_i32(true));
        });
    }

    #[test]
    fn bitand_compiles_native() {
        with_jit_test(|| {
            let k = syx_stdlib::NumericKind::Int.to_byte();
            let module = MirModule {
                functions: vec![flat_fn(
                    "bit_main",
                    vec![
                        MirOp::ConstI32(0b1100),
                        MirOp::ConstI32(0b1010),
                        MirOp::BitAnd { kind: k },
                        MirOp::Return,
                    ],
                )],
                ..Default::default()
            };
            let entry = compile_hot_function(&module, "bit_main").expect("BitAnd");
            assert_eq!(invoke_native(&entry, &[]).unwrap(), 0b1000);
        });
    }
}
