//! SYX MIR IR data surface — ops, instructions, functions, modules.
//! Extracted in S2-I166 (zero semantics; re-exported from crate root).

use smol_str::SmolStr;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MirOp {
    ConstI32(i32),
    ConstNumeric {
        kind: u8,
        bits: u64,
    },
    ConstNumeric128 {
        kind: u8,
        lo: u64,
        hi: u64,
    },
    ConstStr(String),
    ConstBool(bool),
    ConstNil,
    LoadLocal(u32),
    StoreLocal(u32),
    LoadGlobal(u32),
    StoreGlobal(u32),
    /// Scalar arithmetic; `kind` is [`NumericKind`] byte from `widen_for_binary`.
    Add {
        kind: u8,
    },
    SimdAdd,
    SimdSub,
    SimdMul,
    SimdDiv,
    /// Lane-wise remainder (`%`); integer wrapping rem / float `%`.
    SimdRem,
    SimdEq,
    SimdLt,
    SimdGt,
    SimdNe,
    SimdLe,
    SimdGe,
    SimdAnd,
    SimdOr,
    SimdXor,
    SimdNot,
    /// Lane-wise left shift; shift amount is scalar i32 on the stack.
    SimdShl,
    /// Lane-wise arithmetic right shift; shift amount is scalar i32 on the stack.
    SimdShr,
    /// lane-wise signed minimum (`i32x4`).
    SimdMin,
    /// lane-wise signed maximum (`i32x4`).
    SimdMax,
    /// lane-wise `f32x4` add guest pilot.
    SimdF32Add,
    /// lane-wise `f32x4` sub guest.
    SimdF32Sub,
    /// lane-wise `f32x4` mul guest.
    SimdF32Mul,
    /// lane-wise `f32x4` div guest.
    SimdF32Div,
    /// lane-wise `f64x2` add guest pilot.
    SimdF64Add,
    /// lane-wise `f64x2` sub guest pilot.
    SimdF64Sub,
    /// lane-wise `f64x2` mul guest pilot.
    SimdF64Mul,
    /// lane-wise `f64x2` div guest pilot.
    SimdF64Div,
    /// lane-wise `i16x8` add guest pilot (SIMD8).
    SimdI16Add,
    /// lane-wise `i16x8` sub/mul guest pilot (SIMD8).
    SimdI16Sub,
    SimdI16Mul,
    /// lane-wise `i8x16` add/sub guest pilot (SIMD16).
    SimdI8Add,
    SimdI8Sub,
    /// lane-wise `i8x16` mul guest pilot (SIMD16).
    SimdI8Mul,
    /// lane-wise `i8x16` and guest pilot (SIMD16 logic/shift tail).
    SimdI8And,
    /// lane-wise `i8x16` shl guest pilot (SIMD16 shift lane MVP).
    SimdI8Shl,
    /// lane-wise `i8x16` shr guest pilot (SIMD16 shift lane MVP).
    SimdI8Shr,
    /// lane-wise `i8x16` or guest pilot (SIMD16 logic-or-xor MVP).
    SimdI8Or,
    /// lane-wise `i8x16` xor guest pilot (SIMD16 logic-or-xor MVP).
    SimdI8Xor,
    /// lane-wise `i8x16` not guest pilot (SIMD16 logic-not MVP).
    SimdI8Not,
    /// lane-wise `i8x16` min guest pilot (SIMD16 lane-min-max MVP).
    SimdI8Min,
    /// lane-wise `i8x16` max guest pilot (SIMD16 lane-min-max MVP).
    SimdI8Max,
    /// lane-wise `i8x16` unsigned min guest pilot (SIMD16 unsigned-min-max MVP).
    SimdI8UMin,
    /// lane-wise `i8x16` unsigned max guest pilot (SIMD16 unsigned-min-max MVP).
    SimdI8UMax,
    /// lane-wise `i8x16` abs guest pilot (SIMD16 abs MVP).
    SimdI8Abs,
    /// lane-wise `i8x16` neg guest pilot (SIMD16 neg MVP).
    SimdI8Neg,
    /// `i8x16` extract lane guest pilot (SIMD16 lane-extract-replace MVP).
    SimdI8Extract,
    /// `i8x16` replace lane guest pilot (SIMD16 lane-extract-replace MVP).
    SimdI8Replace,
    /// lane-wise `i8x16` eq guest pilot (SIMD16 compare-lane MVP).
    SimdI8Eq,
    /// lane-wise `i8x16` ne guest pilot (SIMD16 ne MVP).
    SimdI8Ne,
    /// lane-wise `i8x16` le guest pilot (SIMD16 le MVP).
    SimdI8Le,
    /// lane-wise `i8x16` ge guest pilot (SIMD16 ge MVP).
    SimdI8Ge,
    /// lane-wise `i8x16` avgr_u guest pilot (SIMD16 avgr_u MVP).
    SimdI8AvgrU,
    /// lane-wise `i8x16` popcnt guest pilot (SIMD16 popcnt MVP).
    SimdI8Popcnt,
    /// `i8x16` MSB bitmask guest pilot (SIMD16 bitmask MVP).
    SimdI8Bitmask,
    /// `i8x16` all_true guest pilot (SIMD16 all_true MVP).
    SimdI8AllTrue,
    /// `v128.any_true` guest pilot (SIMD16 any_true MVP).
    SimdI8AnyTrue,
    /// lane-wise `i8x16` lt guest pilot (SIMD16 compare-lane MVP).
    SimdI8Lt,
    /// lane-wise `i8x16` gt guest pilot (SIMD16 compare-lane MVP).
    SimdI8Gt,
    /// lane-wise `i8x16` signed saturating add guest pilot.
    SimdI8AddSat,
    /// lane-wise `i8x16` signed saturating sub guest pilot.
    SimdI8SubSat,
    /// fixed-mode `i8x16` shuffle MVP (mode 0=reverse, 1=swap pairs).
    SimdI8Shuffle {
        mode: i32,
    },
    /// lane-wise `i64x2` add guest pilot.
    SimdI64Add,
    /// guest horizontal reduceAdd (extract lanes + add).
    SimdReduceAdd {
        lanes: u8,
        element: u8,
    },
    SimdLoad {
        lanes: u8,
        element: u8,
    },
    SimdStore {
        lanes: u8,
        element: u8,
    },
    SimdShuffle {
        mode: i32,
    },
    Sub {
        kind: u8,
    },
    Mul {
        kind: u8,
    },
    Div {
        kind: u8,
    },
    Mod {
        kind: u8,
    },
    BitAnd {
        kind: u8,
    },
    BitOr {
        kind: u8,
    },
    BitXor {
        kind: u8,
    },
    Shl {
        kind: u8,
    },
    Shr {
        kind: u8,
    },
    Eq,
    Ne,
    Lt {
        kind: u8,
    },
    Le {
        kind: u8,
    },
    Gt {
        kind: u8,
    },
    Ge {
        kind: u8,
    },
    And,
    Or,
    Not,
    Neg {
        kind: u8,
    },
    BitNot {
        kind: u8,
    },
    Print,
    Pop,
    ConcatStr,
    ToStr,
    Jump(u32),
    JumpIfFalse(u32),
    Call(SmolStr),
    /// Indirect call: fn index on stack (protocol witness / vtable dispatch).
    CallIndirect(u32),
    /// Resolved at codegen merge to `ConstI32(function_index)` for vtable slots.
    ConstFnIndex(String),
    Return,
    Dup,
    JumpIfNil(u32),
    CallHost(u32),
    MakeClosure(SmolStr, u32),
    CallClosure(u32),
    ActorCall(SmolStr),
    ActorRegister,
    CallWitness(u32, u32),
    MakeIterator,
    IteratorNext,
    AwaitPoll,
    AwaitSuspend {
        resume_fn: u32,
        state: u32,
    },
    ActorSend(SmolStr),
    DictBuild(u32),
    ArrayBuild(u32),
    SetBuild(u32),
    ObjectGet,
    /// Known field or slot load. Same stack effect as `ObjectGet`; the key is a compile-time name.
    FieldGet,
    ObjectSet,
    /// mark-sweep + compact unified heap (mir-run / WASM / Native tier-2E).
    HeapCompact,
    ArrayGet,
    ArraySet,
    ValueEq,
    ValueNe,
    /// opaque `==` via CallWitness codegen path.
    OpaqueValueEq,
    RefEq,
    RefNe,
    BeginTry(u32),
    EndTry,
    Catch,
    Throw,
    /// After evaluating a throwing expression, branch to `err_block` if an error is pending.
    BindResult(u32),
    /// Propagate the error on the stack as an early return from the current function.
    ReturnErr,
    TaskSpawn(SmolStr),
    TaskJoin,
    /// `super.init(...)` on existing subclass `self` (parity with codegen `CallSuper`).
    CallSuper(SmolStr),
    /// homogeneous array sort via Comparable witness compare loop.
    ArrSorted,
    /// Integer narrowing / numeric conversion (`Int` → `Int8`, etc.).
    NumericCast {
        from: u8,
        to: u8,
    },
}

/// Suite-1 / EC-M1-3 pilot MirOps (arith, branch, call, string). Must not silently no-op.
pub fn is_suite1_pilot_mir_op(op: &MirOp) -> bool {
    matches!(
        op,
        MirOp::ConstI32(_)
            | MirOp::ConstNumeric { .. }
            | MirOp::ConstNumeric128 { .. }
            | MirOp::ConstStr(_)
            | MirOp::ConstBool(_)
            | MirOp::ConstNil
            | MirOp::LoadLocal(_)
            // LoadGlobal Δ=(0,1) like LoadLocal (VM push; track-through).
            | MirOp::LoadGlobal(_)
            | MirOp::StoreLocal(_)
            // StoreGlobal Δ=(1,0) like StoreLocal (VM pop; track-through).
            // Empty-stack underflow reuses MIR063 (stack special-case; ≠ MIR004).
            | MirOp::StoreGlobal(_)
            // Pop Δ=(1,0) like StoreLocal (VM discard; track-through).
            // Empty-stack underflow reuses MIR024 (stack special-case; ≠ MIR004).
            | MirOp::Pop
            // Throw Δ=(1,0) like StoreLocal/Pop (VM pop error; track-through).
            // Empty-stack underflow reuses MIR070 (stack special-case; ≠ MIR004). ≠ MIR009.
            | MirOp::Throw
            // ReturnErr Δ=(1,0) like StoreLocal/Pop/Throw (VM pop error; track-through).
            // Empty-stack underflow reuses MIR071 (stack special-case; ≠ MIR004). ≠ MIR009.
            | MirOp::ReturnErr
            // Dup Δ=(1,2) (VM peek/copy; track-through).
            // Empty-stack underflow reuses MIR032 (stack special-case; ≠ MIR004).
            | MirOp::Dup
            // ToStr Δ=(1,1) like Print (VM to_string; track-through).
            // Empty-stack underflow reuses MIR033 (stack special-case; ≠ MIR004).
            | MirOp::ToStr
            // Not Δ=(1,1) like Print/ToStr (VM BoolNot; track-through).
            // Empty-stack underflow reuses MIR034 (stack special-case; ≠ MIR004).
            | MirOp::Not
            // Neg Δ=(1,1) like Print/ToStr/Not (VM NumericNeg; track-through).
            // Empty-stack underflow reuses MIR035 (stack special-case; ≠ MIR004).
            | MirOp::Neg { .. }
            // BitNot Δ=(1,1) like Print/ToStr/Not/Neg (VM NumericBitNot; track-through).
            // Empty-stack underflow reuses MIR036 (stack special-case; ≠ MIR004).
            | MirOp::BitNot { .. }
            // NumericCast Δ=(1,1) like Print/ToStr/Not/Neg/BitNot (VM cast; track-through).
            // Empty-stack underflow reuses MIR037 (stack special-case; ≠ MIR004).
            | MirOp::NumericCast { .. }
            | MirOp::Add { .. }
            | MirOp::Sub { .. }
            | MirOp::Mul { .. }
            | MirOp::Div { .. }
            // Mod Δ=(2,1) like Add (VM NumericMod; track-through).
            // Empty-stack underflow reuses MIR044 (stack special-case; ≠ MIR004).
            | MirOp::Mod { .. }
            // Eq Δ=(2,1) like Add/Mod (VM Eq; track-through).
            // Empty-stack underflow reuses MIR045 (stack special-case; ≠ MIR004).
            | MirOp::Eq
            // Ne Δ=(2,1) like Add/Mod/Eq (VM Ne; track-through).
            // Empty-stack underflow reuses MIR046 (stack special-case; ≠ MIR004).
            | MirOp::Ne
            // Lt Δ=(2,1) like Add/Mod/Eq/Ne (VM Lt; track-through).
            // Empty-stack underflow reuses MIR047 (stack special-case; ≠ MIR004).
            | MirOp::Lt { .. }
            // Le Δ=(2,1) like Add/Mod/Eq/Ne/Lt (VM Le; track-through).
            // Empty-stack underflow reuses MIR048 (stack special-case; ≠ MIR004).
            | MirOp::Le { .. }
            // Gt Δ=(2,1) like Add/Mod/Eq/Ne/Lt/Le (VM Gt; track-through).
            // Empty-stack underflow reuses MIR049 (stack special-case; ≠ MIR004).
            | MirOp::Gt { .. }
            // Ge Δ=(2,1) like Add/Mod/Eq/Ne/Lt/Le/Gt (VM Ge; track-through).
            // Empty-stack underflow reuses MIR050 (stack special-case; ≠ MIR004).
            | MirOp::Ge { .. }
            // And Δ=(2,1) like Add/Mod/…/Ge (VM And; track-through).
            // Empty-stack underflow reuses MIR051 (stack special-case; ≠ MIR004).
            | MirOp::And
            // Or Δ=(2,1) like Add/Mod/…/And (VM Or; track-through).
            // Empty-stack underflow reuses MIR052 (stack special-case; ≠ MIR004).
            | MirOp::Or
            // ConcatStr Δ=(2,1) like Add/Mod/…/Or (VM ConcatStr; track-through).
            // Empty-stack underflow reuses MIR053 (stack special-case; ≠ MIR004).
            | MirOp::ConcatStr
            // ValueEq Δ=(2,1) like Add/Mod/…/ConcatStr (VM ValueEq; track-through).
            // Empty-stack underflow reuses MIR054 (stack special-case; ≠ MIR004).
            | MirOp::ValueEq
            // ValueNe Δ=(2,1) like Add/Mod/…/ValueEq (VM ValueNe; track-through).
            // Empty-stack underflow reuses MIR055 (stack special-case; ≠ MIR004).
            | MirOp::ValueNe
            // RefEq Δ=(2,1) like Add/Mod/…/ValueNe (VM RefEq; track-through).
            // Empty-stack underflow reuses MIR056 (stack special-case; ≠ MIR004).
            | MirOp::RefEq
            // RefNe Δ=(2,1) like Add/Mod/…/RefEq (VM RefNe; track-through).
            // Empty-stack underflow reuses MIR057 (stack special-case; ≠ MIR004).
            | MirOp::RefNe
            // ArrayGet Δ=(2,1) like Add/Mod/…/RefNe (VM ArrayGet; track-through).
            // Empty-stack underflow reuses MIR058 (stack special-case; ≠ MIR004).
            | MirOp::ArrayGet
            // ObjectGet Δ=(2,1) like Add/Mod/…/ArrayGet (VM ObjectGet; track-through).
            // Empty-stack underflow reuses MIR059 (stack special-case; ≠ MIR004).
            | MirOp::ObjectGet
            | MirOp::FieldGet
            // OpaqueValueEq Δ=(2,1) like Add/Mod/…/ObjectGet (MIR OpaqueValueEq; track-through).
            // Empty-stack underflow reuses MIR062 (stack special-case; ≠ MIR004).
            | MirOp::OpaqueValueEq
            // BitAnd Δ=(2,1) like Add/Mod/…/OpaqueValueEq (VM BitAnd; track-through).
            // Empty-stack underflow reuses MIR039 (stack special-case; ≠ MIR004).
            | MirOp::BitAnd { .. }
            // BitOr Δ=(2,1) like Add/Mod/…/BitAnd (VM BitOr; track-through).
            // Empty-stack underflow reuses MIR040 (stack special-case; ≠ MIR004).
            | MirOp::BitOr { .. }
            // BitXor Δ=(2,1) like Add/Mod/…/BitOr (VM BitXor; track-through).
            // Empty-stack underflow reuses MIR041 (stack special-case; ≠ MIR004).
            | MirOp::BitXor { .. }
            // Shl Δ=(2,1) like Add/Mod/…/BitXor (VM Shl; track-through).
            // Empty-stack underflow reuses MIR042 (stack special-case; ≠ MIR004).
            | MirOp::Shl { .. }
            // Shr Δ=(2,1) like Add/Mod/…/Shl (VM Shr; track-through).
            // Empty-stack underflow reuses MIR043 (stack special-case; ≠ MIR004).
            | MirOp::Shr { .. }
            // ArraySet Δ=(3,1) (VM ArraySet; track-through; ≠ (2,1) ladder).
            // Empty-stack underflow reuses MIR060 (stack special-case; ≠ MIR004).
            | MirOp::ArraySet
            // ObjectSet Δ=(3,1) (VM ObjectSet; track-through; ≠ (2,1) ladder).
            // Empty-stack underflow reuses MIR061 (stack special-case; ≠ MIR004).
            | MirOp::ObjectSet
            // ArrSorted Δ=(1,1) like Print/ToStr/…/NumericCast (VM ArrSorted; track-through).
            // Empty-stack underflow reuses MIR064 (stack special-case; ≠ MIR004).
            | MirOp::ArrSorted
            // MakeIterator Δ=(1,1) like Print/ToStr/…/ArrSorted (VM MakeIterator; track-through).
            // Empty-stack underflow reuses MIR067 (stack special-case; ≠ MIR004).
            | MirOp::MakeIterator
            // ActorRegister Δ=(1,1) like Print/ToStr/…/MakeIterator (VM ActorRegister; track-through).
            // Empty-stack underflow reuses MIR066 (stack special-case; ≠ MIR004).
            | MirOp::ActorRegister
            // TaskJoin Δ=(1,1) like Print/ToStr/…/ActorRegister (VM TaskJoin; track-through).
            // Empty-stack underflow reuses MIR068 (stack special-case; ≠ MIR004).
            | MirOp::TaskJoin
            // AwaitSuspend Δ=(1,1) like Print/ToStr/…/TaskJoin (VM AwaitSuspend; track-through).
            // Empty-stack underflow reuses MIR069 (stack special-case; ≠ MIR004). ≠ MIR015 resume_fn OOB.
            | MirOp::AwaitSuspend { .. }
            // IteratorNext Δ=(1,1) like Print/ToStr/…/AwaitSuspend (nominal; ≠ VM success +3).
            // Empty-stack underflow reuses MIR076 (stack special-case; ≠ MIR004).
            | MirOp::IteratorNext
            // CallClosure Δ=(1,1) like Print/ToStr/…/IteratorNext (nominal; ≠ VM (1+n,1) full arity).
            // Empty-stack underflow reuses MIR079 (stack special-case; ≠ MIR004).
            | MirOp::CallClosure(_)
            | MirOp::Print
            | MirOp::Jump(_)
            // AwaitPoll Δ=(0,0) like Jump (VM cooperative_yield; track-through).
            | MirOp::AwaitPoll
            | MirOp::JumpIfFalse(_)
            // JumpIfNil Δ=(1,0) like JumpIfFalse (conservative pop; track-through).
            // Empty-stack underflow reuses MIR074 (stack special-case; ≠ MIR004).
            // ≠ MIR007 tag / path-sensitive JumpIfNil height / VM non-nil leave-stack.
            | MirOp::JumpIfNil(_)
            | MirOp::Call(_)
            // ActorCall Δ=(n,1) like Call (VM actor invoke; track-through).
            // Empty/underflow reuses MIR075 (stack special-case; ≠ MIR004). ≠ MIR016.
            | MirOp::ActorCall(_)
            // ActorSend Δ=(n,1) like Call/ActorCall (VM actor send; track-through).
            // Empty/underflow reuses MIR072 (stack special-case; ≠ MIR004). ≠ MIR016.
            | MirOp::ActorSend(_)
            // TaskSpawn Δ=(n,1) like Call/ActorCall/ActorSend (VM task spawn; track-through).
            // Empty/underflow reuses MIR073 (stack special-case; ≠ MIR004). ≠ MIR016.
            | MirOp::TaskSpawn(_)
            // CallSuper Δ=(n,1) like Call/…/TaskSpawn (nominal via callees; track-through).
            // Empty/underflow reuses MIR078 (stack special-case; ≠ MIR004). ≠ MIR016.
            // ≠ _init self+args path / true implicit CallSuper.
            | MirOp::CallSuper(_)
            // CallWitness Δ=(n,1) via method index (functions[method].param_count; track-through).
            // Empty/underflow reuses MIR077 (stack special-case; ≠ MIR004). ≠ MIR015 index OOB.
            // ≠ full witness arity semantics.
            | MirOp::CallWitness(_, _)
            // CallIndirect Δ=(n+1,1) via immediate n (fn-idx + n args; track-through).
            // Empty/underflow reuses MIR065 (stack special-case; ≠ MIR004). ≠ full arity / ObjectGet→fn.
            | MirOp::CallIndirect(_)
            // MakeClosure Δ=(cap,1) via immediate cap (track-through).
            // Empty/underflow reuses MIR038 (stack special-case; ≠ MIR004). ≠ MIR016 name resolve.
            // ≠ CallClosure full arity.
            | MirOp::MakeClosure(_, _)
            // Array/Dict/SetBuild Δ via immediates (track-through).
            // Empty/underflow reuses MIR017 (stack special-case; ≠ MIR004). Align build-immediate track-through.
            | MirOp::ArrayBuild(_)
            | MirOp::DictBuild(_)
            | MirOp::SetBuild(_)
            | MirOp::Return
            | MirOp::CallHost(_)
    )
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MirInstr {
    pub dest: Option<u32>,
    pub op: MirOp,
    /// Source byte span `(start, len)` for DAP breakpoint mapping.
    #[serde(default)]
    pub span: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MirBlock {
    pub id: u32,
    pub instructions: Vec<MirInstr>,
    pub successors: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MirFunction {
    pub name: SmolStr,
    pub param_count: u32,
    pub local_count: u32,
    pub entry: u32,
    pub blocks: Vec<MirBlock>,
    pub instructions: Vec<MirInstr>,
    /// Debug: source names for local slots (DAP Variables).
    #[serde(default)]
    pub local_names: Vec<SmolStr>,
    /// Debug: static types for local slots.
    #[serde(default)]
    pub local_types: Vec<SmolStr>,
    /// PC of first init body stmt (after dict/vtable setup) for `CallSuper` on `_init`.
    #[serde(default)]
    pub init_body_pc: u32,
    /// PC of MutRefCell wrap epilogue (super init stops here).
    #[serde(default)]
    pub init_wrap_pc: u32,
    /// optional owner [`ModuleId`] (= index into [`MirModule:module_names`]).
    /// `None` = unset (stdlib merge / single-file / legacy OK). ≠ full DefId graph.
    #[serde(default)]
    pub owner_module: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MirModule {
    pub functions: Vec<MirFunction>,
    /// Explicit AOT export roots beyond `main` (W440 / ADR-784).
    /// Empty ⇒ default emit/compact remain main-only. Non-empty ⇒ default paths use
    /// [`llvm_emit_function_names`] / [`compact_module_for_aot_blob`] with these roots.
    /// ≠ language-level `Module.exports` auto-discovery.
    #[serde(default)]
    pub aot_export_roots: Vec<SmolStr>,
    /// ordered module identity names (typically path stems from ModuleGraph.order).
    /// Empty ⇒ single-file / no graph populate (MirModIndex empty is OK).
    /// ≠ DefId · ≠ Call(ModuleId) IR · ≠ AST `Module.name` (often `"main"`).
    #[serde(default)]
    pub module_names: Vec<SmolStr>,
    /// declared global slot bound (`VarGlobal` count at lower).
    /// `LoadGlobal`/`StoreGlobal` must use `i < global_count`. Default 0 = no globals /
    /// legacy OK until populate. ≠ global name table · ≠ cross-module remap.
    #[serde(default)]
    pub global_count: u32,
}

/// Borrow [`MirModule::aot_export_roots`] as `&str` refs for emit/compact helpers.
///
/// Also keeps functions whose names appear as `ConstStr` (e.g. `Http.serve(..., "hnHandle")`
/// GUI click handlers) so empty-runtime AOT still `register_native_fn` them.
pub fn mir_module_aot_export_root_refs(module: &MirModule) -> Vec<&str> {
    let mut roots: Vec<&str> = module.aot_export_roots.iter().map(|s| s.as_str()).collect();
    let name_set: std::collections::HashSet<&str> =
        module.functions.iter().map(|f| f.name.as_str()).collect();
    let mut push_if_fn = |s: &str| {
        if name_set.contains(s) && !roots.contains(&s) {
            if let Some(f) = module.functions.iter().find(|f| f.name.as_str() == s) {
                roots.push(f.name.as_str());
            }
        }
    };
    for f in &module.functions {
        for instr in &f.instructions {
            if let MirOp::ConstStr(s) = &instr.op {
                push_if_fn(s.as_str());
            }
        }
        for block in &f.blocks {
            for instr in &block.instructions {
                if let MirOp::ConstStr(s) = &instr.op {
                    push_if_fn(s.as_str());
                }
            }
        }
    }
    roots
}
