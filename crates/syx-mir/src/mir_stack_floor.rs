//! C-3d: thin MIR value-stack height floor for suite1/pilot ops (fail-closed).
//! Not a full MirOp / cross-block join / type verifier.
//! Stack deltas follow mir-run SSOT (Print Δ=0).

use crate::mir_diag::mir_error;
use crate::mir_types::{is_suite1_pilot_mir_op, MirFunction, MirInstr, MirModule, MirOp};
use indexmap::IndexMap;
use smol_str::SmolStr;
use syx_diagnostics::SyxResult;

/// pops / pushes for a pilot op. `None` = skip (CallHost, unknown Call, or CallWitness OOB).
fn pilot_stack_effect(
    op: &MirOp,
    callees: &IndexMap<SmolStr, u32>,
    by_index: &[u32],
) -> Option<(u32, u32)> {
    match op {
        MirOp::ConstI32(_)
        | MirOp::ConstStr(_)
        | MirOp::ConstBool(_)
        | MirOp::ConstNil
        | MirOp::LoadLocal(_) | MirOp::LoadGlobal(_) => Some((0, 1)),
        MirOp::StoreLocal(_) | MirOp::StoreGlobal(_) | MirOp::Pop | MirOp::Throw | MirOp::ReturnErr => Some((1, 0)),
        // Peek + push copy: need ≥1, net +1 → (1, 2).
        MirOp::Dup => Some((1, 2)),
        MirOp::Add { .. } | MirOp::Sub { .. } | MirOp::Mul { .. } | MirOp::Div { .. } | MirOp::Mod { .. } | MirOp::Eq | MirOp::Ne | MirOp::Lt { .. } | MirOp::Le { .. } | MirOp::Gt { .. } | MirOp::Ge { .. } | MirOp::And | MirOp::Or | MirOp::ConcatStr | MirOp::ValueEq | MirOp::ValueNe | MirOp::RefEq | MirOp::RefNe | MirOp::ArrayGet | MirOp::ObjectGet | MirOp::OpaqueValueEq | MirOp::BitAnd { .. } | MirOp::BitOr { .. } | MirOp::BitXor { .. } | MirOp::Shl { .. } | MirOp::Shr { .. } => {
            Some((2, 1))
        }
        // C-3dt/C-3du: ArraySet/ObjectSet Δ=(3,1); independent arms (≠ (2,1) ladder).
        MirOp::ArraySet | MirOp::ObjectSet => Some((3, 1)),
        // mir-run: pop then push back → Δ 0; ToStr/Not/Neg/BitNot/NumericCast/ArrSorted/MakeIterator/ActorRegister/TaskJoin/AwaitSuspend/IteratorNext/CallClosure same pop1 push1 (IteratorNext/CallClosure nominal; ≠ VM +3 / (1+n,1)).
        MirOp::Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot { .. } | MirOp::NumericCast { .. } | MirOp::ArrSorted | MirOp::MakeIterator | MirOp::ActorRegister | MirOp::TaskJoin | MirOp::AwaitSuspend { .. } | MirOp::IteratorNext | MirOp::CallClosure => {
            Some((1, 1))
        }
        MirOp::Jump(_) | MirOp::AwaitPoll => Some((0, 0)),
        MirOp::JumpIfFalse(_) | MirOp::JumpIfNil(_) => Some((1, 0)),
        // Return handled in verify_instr_stream (mir-run Nil pad when empty).
        MirOp::Return => None,
        MirOp::Call(name)
        | MirOp::ActorCall(name)
        | MirOp::ActorSend(name)
        | MirOp::TaskSpawn(name)
        | MirOp::CallSuper(name) => match callees.get(name) {
            Some(&n) => Some((n, 1)),
            None => None, // unknown: skip (MIR003/MIR016 own missing callee; stack floor abandons)
        },
        // C-3ej: CallWitness Δ=(n,1) via method index (≠ callees name table; ≠ MIR015).
        MirOp::CallWitness(_, method) => by_index.get(*method as usize).copied().map(|n| (n, 1)),
        // C-3ek: CallIndirect Δ=(n+1,1) via immediate (fn-idx + n args; ≠ by_index / callees).
        MirOp::CallIndirect(n) => Some((*n + 1, 1)),
        // C-3el: MakeClosure Δ=(cap,1) via immediate (≠ MIR016 name resolve; ≠ CallClosure arity).
        MirOp::MakeClosure(_, cap) => Some((*cap, 1)),
        // C-3em: Build Δ via immediates (align C-3q; ≠ MIR004).
        MirOp::ArrayBuild(n) | MirOp::SetBuild(n) => Some((*n, 1)),
        MirOp::DictBuild(n) => Some((n.saturating_mul(2), 1)),
        // Host arity not in MIR immediates — skip even though pilot-listed.
        MirOp::CallHost(_) => None,
        _ => None,
    }
}

fn op_label(op: &MirOp) -> &'static str {
    match op {
        MirOp::ConstI32(_) => "ConstI32",
        MirOp::ConstStr(_) => "ConstStr",
        MirOp::ConstBool(_) => "ConstBool",
        MirOp::ConstNil => "ConstNil",
        MirOp::LoadLocal(_) => "LoadLocal",
        MirOp::LoadGlobal(_) => "LoadGlobal",
        MirOp::StoreLocal(_) => "StoreLocal",
        MirOp::StoreGlobal(_) => "StoreGlobal",
        MirOp::Pop => "Pop",
        MirOp::Throw => "Throw",
        MirOp::ReturnErr => "ReturnErr",
        MirOp::Dup => "Dup",
        MirOp::Add { .. } => "Add",
        MirOp::Sub { .. } => "Sub",
        MirOp::Mul { .. } => "Mul",
        MirOp::Div { .. } => "Div",
        MirOp::Mod { .. } => "Mod",
        MirOp::Eq => "Eq",
        MirOp::Ne => "Ne",
        MirOp::Lt { .. } => "Lt",
        MirOp::Le { .. } => "Le",
        MirOp::Gt { .. } => "Gt",
        MirOp::Ge { .. } => "Ge",
        MirOp::And => "And",
        MirOp::Or => "Or",
        MirOp::ConcatStr => "ConcatStr",
        MirOp::ValueEq => "ValueEq",
        MirOp::ValueNe => "ValueNe",
        MirOp::RefEq => "RefEq",
        MirOp::RefNe => "RefNe",
        MirOp::ArrayGet => "ArrayGet",
        MirOp::ObjectGet => "ObjectGet",
        MirOp::OpaqueValueEq => "OpaqueValueEq",
        MirOp::BitAnd { .. } => "BitAnd",
        MirOp::BitOr { .. } => "BitOr",
        MirOp::BitXor { .. } => "BitXor",
        MirOp::Shl { .. } => "Shl",
        MirOp::Shr { .. } => "Shr",
        MirOp::ArraySet => "ArraySet",
        MirOp::ObjectSet => "ObjectSet",
        MirOp::Print => "Print",
        MirOp::ToStr => "ToStr",
        MirOp::Not => "Not",
        MirOp::Neg { .. } => "Neg",
        MirOp::BitNot { .. } => "BitNot",
        MirOp::NumericCast { .. } => "NumericCast",
        MirOp::ArrSorted => "ArrSorted",
        MirOp::MakeIterator => "MakeIterator",
        MirOp::ActorRegister => "ActorRegister",
        MirOp::TaskJoin => "TaskJoin",
        MirOp::AwaitSuspend { .. } => "AwaitSuspend",
        MirOp::IteratorNext => "IteratorNext",
        MirOp::CallClosure => "CallClosure",
        MirOp::Jump(_) => "Jump",
        MirOp::AwaitPoll => "AwaitPoll",
        MirOp::JumpIfFalse(_) => "JumpIfFalse",
        MirOp::JumpIfNil(_) => "JumpIfNil",
        MirOp::Call(_) => "Call",
        MirOp::ActorCall(_) => "ActorCall",
        MirOp::ActorSend(_) => "ActorSend",
        MirOp::TaskSpawn(_) => "TaskSpawn",
        MirOp::CallSuper(_) => "CallSuper",
        MirOp::CallWitness(_, _) => "CallWitness",
        MirOp::CallIndirect(_) => "CallIndirect",
        MirOp::MakeClosure(_, _) => "MakeClosure",
        MirOp::ArrayBuild(_) => "ArrayBuild",
        MirOp::DictBuild(_) => "DictBuild",
        MirOp::SetBuild(_) => "SetBuild",
        MirOp::Return => "Return",
        MirOp::CallHost(_) => "CallHost",
        _ => "Op",
    }
}

fn verify_instr_stream(
    func_name: &SmolStr,
    instructions: &[MirInstr],
    callees: &IndexMap<SmolStr, u32>,
    by_index: &[u32],
) -> SyxResult<()> {
    let mut height: i32 = 0;
    for instr in instructions {
        let op = &instr.op;
        // Non-pilot / CallHost / unresolvable Call: stack Δ unknown.
        // Abandon this stream (do not continue with a stale height — false MIR004).
        if matches!(op, MirOp::CallHost(_)) {
            return Ok(());
        }
        if !is_suite1_pilot_mir_op(op) {
            return Ok(());
        }
        // mir-run Return: `pop().unwrap_or(Nil)`. Empty = Nil pad (not MIR004).
        if matches!(op, MirOp::Return) {
            if height >= 1 {
                height -= 1;
            }
            continue;
        }
        let Some((pops, pushes)) = pilot_stack_effect(op, callees, by_index) else {
            // e.g. Call(name) with unknown callee — abandon stream.
            return Ok(());
        };
        if height < pops as i32 {
            // C-3cp: StoreGlobal underflow reuses MIR063 (C-3bk), not MIR004 —
            // codegen runs this floor before store_global_floor.
            if matches!(op, MirOp::StoreGlobal(_)) {
                return Err(mir_error(
                    format!(
                        "MIR store-global stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cp/C-3bk",
                        op_label(op),
                        func_name
                    ),
                    "MIR063",
                ));
            }
            // C-3cq: Pop underflow reuses MIR024 (C-3x), not MIR004 —
            // codegen runs this floor before pop_stack_floor.
            if matches!(op, MirOp::Pop) {
                return Err(mir_error(
                    format!(
                        "MIR pop-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cq/C-3x",
                        op_label(op),
                        func_name
                    ),
                    "MIR024",
                ));
            }
            // C-3ec: Throw underflow reuses MIR070 (C-3br), not MIR004 —
            // codegen runs this floor before throw_stack_floor. ≠ MIR009.
            if matches!(op, MirOp::Throw) {
                return Err(mir_error(
                    format!(
                        "MIR throw-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ec/C-3br",
                        op_label(op),
                        func_name
                    ),
                    "MIR070",
                ));
            }
            // C-3ed: ReturnErr underflow reuses MIR071 (C-3bs), not MIR004 —
            // codegen runs this floor before return_err_stack_floor. ≠ MIR009.
            if matches!(op, MirOp::ReturnErr) {
                return Err(mir_error(
                    format!(
                        "MIR return-err-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ed/C-3bs",
                        op_label(op),
                        func_name
                    ),
                    "MIR071",
                ));
            }
            // C-3ee: JumpIfNil underflow reuses MIR074 (C-3bv), not MIR004 —
            // codegen runs this floor before jump_if_nil_stack_floor. ≠ MIR007.
            if matches!(op, MirOp::JumpIfNil(_)) {
                return Err(mir_error(
                    format!(
                        "MIR jump-if-nil-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ee/C-3bv",
                        op_label(op),
                        func_name
                    ),
                    "MIR074",
                ));
            }
            // C-3ef: ActorCall underflow reuses MIR075 (C-3bw), not MIR004 —
            // codegen runs this floor before actor_call_stack_floor. ≠ MIR016.
            if matches!(op, MirOp::ActorCall(_)) {
                return Err(mir_error(
                    format!(
                        "MIR actor-call-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ef/C-3bw",
                        op_label(op),
                        func_name
                    ),
                    "MIR075",
                ));
            }
            // C-3eg: ActorSend underflow reuses MIR072 (C-3bt), not MIR004 —
            // codegen runs this floor before actor_send_stack_floor. ≠ MIR016.
            if matches!(op, MirOp::ActorSend(_)) {
                return Err(mir_error(
                    format!(
                        "MIR actor-send-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3eg/C-3bt",
                        op_label(op),
                        func_name
                    ),
                    "MIR072",
                ));
            }
            // C-3eh: TaskSpawn underflow reuses MIR073 (C-3bu), not MIR004 —
            // codegen runs this floor before task_spawn_stack_floor. ≠ MIR016.
            if matches!(op, MirOp::TaskSpawn(_)) {
                return Err(mir_error(
                    format!(
                        "MIR task-spawn-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3eh/C-3bu",
                        op_label(op),
                        func_name
                    ),
                    "MIR073",
                ));
            }
            // C-3ei: CallSuper underflow reuses MIR078 (C-3bz), not MIR004 —
            // codegen runs this floor before call_super_stack_floor. ≠ MIR016 / ≠ _init.
            if matches!(op, MirOp::CallSuper(_)) {
                return Err(mir_error(
                    format!(
                        "MIR call-super-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ei/C-3bz",
                        op_label(op),
                        func_name
                    ),
                    "MIR078",
                ));
            }
            // C-3ej: CallWitness underflow reuses MIR077 (C-3by), not MIR004 —
            // codegen runs this floor before call_witness_stack_floor. ≠ MIR015.
            if matches!(op, MirOp::CallWitness(_, _)) {
                return Err(mir_error(
                    format!(
                        "MIR call-witness-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ej/C-3by",
                        op_label(op),
                        func_name
                    ),
                    "MIR077",
                ));
            }
            // C-3ek: CallIndirect underflow reuses MIR065 (C-3bm), not MIR004 —
            // codegen runs this floor before call_indirect_stack_floor. ≠ full arity.
            if matches!(op, MirOp::CallIndirect(_)) {
                return Err(mir_error(
                    format!(
                        "MIR call-indirect-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ek/C-3bm",
                        op_label(op),
                        func_name
                    ),
                    "MIR065",
                ));
            }
            // C-3el: MakeClosure underflow reuses MIR038 (C-3al), not MIR004 —
            // codegen runs this floor before make_closure_stack_floor. ≠ MIR016.
            if matches!(op, MirOp::MakeClosure(_, _)) {
                return Err(mir_error(
                    format!(
                        "MIR make-closure-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3el/C-3al",
                        op_label(op),
                        func_name
                    ),
                    "MIR038",
                ));
            }
            // C-3em: Build underflow reuses MIR017 (C-3q), not MIR004 —
            // codegen runs this floor before build_stack_floor.
            if matches!(
                op,
                MirOp::ArrayBuild(_) | MirOp::DictBuild(_) | MirOp::SetBuild(_)
            ) {
                return Err(mir_error(
                    format!(
                        "MIR build-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3em/C-3q",
                        op_label(op),
                        func_name
                    ),
                    "MIR017",
                ));
            }
            // C-3cr: Dup underflow reuses MIR032 (C-3af), not MIR004 —
            // codegen runs this floor before dup_stack_floor.
            if matches!(op, MirOp::Dup) {
                return Err(mir_error(
                    format!(
                        "MIR dup-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cr/C-3af",
                        op_label(op),
                        func_name
                    ),
                    "MIR032",
                ));
            }
            // C-3cs: ToStr underflow reuses MIR033 (C-3ag), not MIR004 —
            // codegen runs this floor before tostr_stack_floor.
            if matches!(op, MirOp::ToStr) {
                return Err(mir_error(
                    format!(
                        "MIR tostr-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cs/C-3ag",
                        op_label(op),
                        func_name
                    ),
                    "MIR033",
                ));
            }
            // C-3ct: Not underflow reuses MIR034 (C-3ah), not MIR004 —
            // codegen runs this floor before not_stack_floor.
            if matches!(op, MirOp::Not) {
                return Err(mir_error(
                    format!(
                        "MIR not-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ct/C-3ah",
                        op_label(op),
                        func_name
                    ),
                    "MIR034",
                ));
            }
            // C-3cu: Neg underflow reuses MIR035 (C-3ai), not MIR004 —
            // codegen runs this floor before neg_stack_floor.
            if matches!(op, MirOp::Neg { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR neg-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cu/C-3ai",
                        op_label(op),
                        func_name
                    ),
                    "MIR035",
                ));
            }
            // C-3cv: BitNot underflow reuses MIR036 (C-3aj), not MIR004 —
            // codegen runs this floor before bitnot_stack_floor.
            if matches!(op, MirOp::BitNot { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR bitnot-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cv/C-3aj",
                        op_label(op),
                        func_name
                    ),
                    "MIR036",
                ));
            }
            // C-3cw: NumericCast underflow reuses MIR037 (C-3ak), not MIR004 —
            // codegen runs this floor before numeric_cast_stack_floor.
            if matches!(op, MirOp::NumericCast { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR numeric-cast-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cw/C-3ak",
                        op_label(op),
                        func_name
                    ),
                    "MIR037",
                ));
            }
            // C-3dv: ArrSorted underflow reuses MIR064 (C-3bl), not MIR004 —
            // codegen runs this floor before arr_sorted_stack_floor.
            if matches!(op, MirOp::ArrSorted) {
                return Err(mir_error(
                    format!(
                        "MIR arr-sorted-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dv/C-3bl",
                        op_label(op),
                        func_name
                    ),
                    "MIR064",
                ));
            }
            // C-3dw: MakeIterator underflow reuses MIR067 (C-3bo), not MIR004 —
            // codegen runs this floor before make_iterator_stack_floor.
            if matches!(op, MirOp::MakeIterator) {
                return Err(mir_error(
                    format!(
                        "MIR make-iterator-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dw/C-3bo",
                        op_label(op),
                        func_name
                    ),
                    "MIR067",
                ));
            }
            // C-3dx: ActorRegister underflow reuses MIR066 (C-3bn), not MIR004 —
            // codegen runs this floor before actor_register_stack_floor.
            if matches!(op, MirOp::ActorRegister) {
                return Err(mir_error(
                    format!(
                        "MIR actor-register-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dx/C-3bn",
                        op_label(op),
                        func_name
                    ),
                    "MIR066",
                ));
            }
            // C-3dy: TaskJoin underflow reuses MIR068 (C-3bp), not MIR004 —
            // codegen runs this floor before task_join_stack_floor.
            if matches!(op, MirOp::TaskJoin) {
                return Err(mir_error(
                    format!(
                        "MIR task-join-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dy/C-3bp",
                        op_label(op),
                        func_name
                    ),
                    "MIR068",
                ));
            }
            // C-3dz: AwaitSuspend underflow reuses MIR069 (C-3bq), not MIR004 —
            // codegen runs this floor before await_suspend_stack_floor. ≠ MIR015.
            if matches!(op, MirOp::AwaitSuspend { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR await-suspend-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dz/C-3bq",
                        op_label(op),
                        func_name
                    ),
                    "MIR069",
                ));
            }
            // C-3ea: IteratorNext underflow reuses MIR076 (C-3bx), not MIR004 —
            // codegen runs this floor before iterator_next_stack_floor. ≠ VM success +3.
            if matches!(op, MirOp::IteratorNext) {
                return Err(mir_error(
                    format!(
                        "MIR iterator-next-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ea/C-3bx",
                        op_label(op),
                        func_name
                    ),
                    "MIR076",
                ));
            }
            // C-3eb: CallClosure underflow reuses MIR079 (C-3ca), not MIR004 —
            // codegen runs this floor before call_closure_stack_floor. ≠ VM (1+n,1).
            if matches!(op, MirOp::CallClosure) {
                return Err(mir_error(
                    format!(
                        "MIR call-closure-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3eb/C-3ca",
                        op_label(op),
                        func_name
                    ),
                    "MIR079",
                ));
            }
            // C-3cx: Mod underflow reuses MIR044 (C-3ar), not MIR004 —
            // codegen runs this floor before mod_stack_floor.
            if matches!(op, MirOp::Mod { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR mod-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cx/C-3ar",
                        op_label(op),
                        func_name
                    ),
                    "MIR044",
                ));
            }
            // C-3cy: Eq underflow reuses MIR045 (C-3as), not MIR004 —
            // codegen runs this floor before eq_stack_floor.
            if matches!(op, MirOp::Eq) {
                return Err(mir_error(
                    format!(
                        "MIR eq-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cy/C-3as",
                        op_label(op),
                        func_name
                    ),
                    "MIR045",
                ));
            }
            // C-3cz: Ne underflow reuses MIR046 (C-3at), not MIR004 —
            // codegen runs this floor before ne_stack_floor.
            if matches!(op, MirOp::Ne) {
                return Err(mir_error(
                    format!(
                        "MIR ne-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3cz/C-3at",
                        op_label(op),
                        func_name
                    ),
                    "MIR046",
                ));
            }
            // C-3da: Lt underflow reuses MIR047 (C-3au), not MIR004 —
            // codegen runs this floor before lt_stack_floor.
            if matches!(op, MirOp::Lt { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR lt-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3da/C-3au",
                        op_label(op),
                        func_name
                    ),
                    "MIR047",
                ));
            }
            // C-3db: Le underflow reuses MIR048 (C-3av), not MIR004 —
            // codegen runs this floor before le_stack_floor.
            if matches!(op, MirOp::Le { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR le-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3db/C-3av",
                        op_label(op),
                        func_name
                    ),
                    "MIR048",
                ));
            }
            // C-3dc: Gt underflow reuses MIR049 (C-3aw), not MIR004 —
            // codegen runs this floor before gt_stack_floor.
            if matches!(op, MirOp::Gt { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR gt-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dc/C-3aw",
                        op_label(op),
                        func_name
                    ),
                    "MIR049",
                ));
            }
            // C-3dd: Ge underflow reuses MIR050 (C-3ax), not MIR004 —
            // codegen runs this floor before ge_stack_floor.
            if matches!(op, MirOp::Ge { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR ge-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dd/C-3ax",
                        op_label(op),
                        func_name
                    ),
                    "MIR050",
                ));
            }
            // C-3de: And underflow reuses MIR051 (C-3ay), not MIR004 —
            // codegen runs this floor before and_stack_floor.
            if matches!(op, MirOp::And) {
                return Err(mir_error(
                    format!(
                        "MIR and-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3de/C-3ay",
                        op_label(op),
                        func_name
                    ),
                    "MIR051",
                ));
            }
            // C-3df: Or underflow reuses MIR052 (C-3az), not MIR004 —
            // codegen runs this floor before or_stack_floor.
            if matches!(op, MirOp::Or) {
                return Err(mir_error(
                    format!(
                        "MIR or-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3df/C-3az",
                        op_label(op),
                        func_name
                    ),
                    "MIR052",
                ));
            }
            // C-3dg: ConcatStr underflow reuses MIR053 (C-3ba), not MIR004 —
            // codegen runs this floor before concat_str_stack_floor.
            if matches!(op, MirOp::ConcatStr) {
                return Err(mir_error(
                    format!(
                        "MIR concat-str-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dg/C-3ba",
                        op_label(op),
                        func_name
                    ),
                    "MIR053",
                ));
            }
            // C-3dh: ValueEq underflow reuses MIR054 (C-3bb), not MIR004 —
            // codegen runs this floor before value_eq_stack_floor.
            if matches!(op, MirOp::ValueEq) {
                return Err(mir_error(
                    format!(
                        "MIR value-eq-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dh/C-3bb",
                        op_label(op),
                        func_name
                    ),
                    "MIR054",
                ));
            }
            // C-3di: ValueNe underflow reuses MIR055 (C-3bc), not MIR004 —
            // codegen runs this floor before value_ne_stack_floor.
            if matches!(op, MirOp::ValueNe) {
                return Err(mir_error(
                    format!(
                        "MIR value-ne-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3di/C-3bc",
                        op_label(op),
                        func_name
                    ),
                    "MIR055",
                ));
            }
            // C-3dj: RefEq underflow reuses MIR056 (C-3bd), not MIR004 —
            // codegen runs this floor before ref_eq_stack_floor.
            if matches!(op, MirOp::RefEq) {
                return Err(mir_error(
                    format!(
                        "MIR ref-eq-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dj/C-3bd",
                        op_label(op),
                        func_name
                    ),
                    "MIR056",
                ));
            }
            // C-3dk: RefNe underflow reuses MIR057 (C-3be), not MIR004 —
            // codegen runs this floor before ref_ne_stack_floor.
            if matches!(op, MirOp::RefNe) {
                return Err(mir_error(
                    format!(
                        "MIR ref-ne-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dk/C-3be",
                        op_label(op),
                        func_name
                    ),
                    "MIR057",
                ));
            }
            // C-3dl: ArrayGet underflow reuses MIR058 (C-3bf), not MIR004 —
            // codegen runs this floor before array_get_stack_floor.
            if matches!(op, MirOp::ArrayGet) {
                return Err(mir_error(
                    format!(
                        "MIR array-get-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dl/C-3bf",
                        op_label(op),
                        func_name
                    ),
                    "MIR058",
                ));
            }
            // C-3dm: ObjectGet underflow reuses MIR059 (C-3bg), not MIR004 —
            // codegen runs this floor before object_get_stack_floor.
            if matches!(op, MirOp::ObjectGet) {
                return Err(mir_error(
                    format!(
                        "MIR object-get-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dm/C-3bg",
                        op_label(op),
                        func_name
                    ),
                    "MIR059",
                ));
            }
            // C-3dn: OpaqueValueEq underflow reuses MIR062 (C-3bj), not MIR004 —
            // codegen runs this floor before opaque_value_eq_stack_floor.
            if matches!(op, MirOp::OpaqueValueEq) {
                return Err(mir_error(
                    format!(
                        "MIR opaque-value-eq-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dn/C-3bj",
                        op_label(op),
                        func_name
                    ),
                    "MIR062",
                ));
            }
            // C-3do: BitAnd underflow reuses MIR039 (C-3am), not MIR004 —
            // codegen runs this floor before bitand_stack_floor.
            if matches!(op, MirOp::BitAnd { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR bitand-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3do/C-3am",
                        op_label(op),
                        func_name
                    ),
                    "MIR039",
                ));
            }
            // C-3dp: BitOr underflow reuses MIR040 (C-3an), not MIR004 —
            // codegen runs this floor before bitor_stack_floor.
            if matches!(op, MirOp::BitOr { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR bitor-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dp/C-3an",
                        op_label(op),
                        func_name
                    ),
                    "MIR040",
                ));
            }
            // C-3dq: BitXor underflow reuses MIR041 (C-3ao), not MIR004 —
            // codegen runs this floor before bitxor_stack_floor.
            if matches!(op, MirOp::BitXor { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR bitxor-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dq/C-3ao",
                        op_label(op),
                        func_name
                    ),
                    "MIR041",
                ));
            }
            // C-3dr: Shl underflow reuses MIR042 (C-3ap), not MIR004 —
            // codegen runs this floor before shl_stack_floor.
            if matches!(op, MirOp::Shl { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR shl-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dr/C-3ap",
                        op_label(op),
                        func_name
                    ),
                    "MIR042",
                ));
            }
            // C-3ds: Shr underflow reuses MIR043 (C-3aq), not MIR004 —
            // codegen runs this floor before shr_stack_floor.
            if matches!(op, MirOp::Shr { .. }) {
                return Err(mir_error(
                    format!(
                        "MIR shr-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3ds/C-3aq",
                        op_label(op),
                        func_name
                    ),
                    "MIR043",
                ));
            }
            // C-3dt: ArraySet underflow reuses MIR060 (C-3bh), not MIR004 —
            // codegen runs this floor before array_set_stack_floor.
            if matches!(op, MirOp::ArraySet) {
                return Err(mir_error(
                    format!(
                        "MIR array-set-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3dt/C-3bh",
                        op_label(op),
                        func_name
                    ),
                    "MIR060",
                ));
            }
            // C-3du: ObjectSet underflow reuses MIR061 (C-3bi), not MIR004 —
            // codegen runs this floor before object_set_stack_floor.
            if matches!(op, MirOp::ObjectSet) {
                return Err(mir_error(
                    format!(
                        "MIR object-set-stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3du/C-3bi",
                        op_label(op),
                        func_name
                    ),
                    "MIR061",
                ));
            }
            return Err(mir_error(
                format!(
                    "MIR stack floor: stack underflow before {} in '{}'; height={height} pops={pops}; C-3d",
                    op_label(op),
                    func_name
                ),
                "MIR004",
            ));
        }
        height = height - pops as i32 + pushes as i32;
    }
    Ok(())
}

fn verify_function_stack_floor(
    func: &MirFunction,
    callees: &IndexMap<SmolStr, u32>,
    by_index: &[u32],
) -> SyxResult<()> {
    if !func.blocks.is_empty() {
        // Thin floor: no cross-block join φ. Non-entry blocks have unknown
        // incoming height (e.g. for-in StoreLocal of iterator value) — skip them.
        for block in &func.blocks {
            if block.id != func.entry {
                continue;
            }
            verify_instr_stream(&func.name, &block.instructions, callees, by_index)?;
        }
        return Ok(());
    }
    verify_instr_stream(&func.name, &func.instructions, callees, by_index)
}

fn callee_param_counts<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> IndexMap<SmolStr, u32> {
    let mut map = IndexMap::new();
    for f in functions {
        // First wins (C-3a unique path already collapsed conflicts).
        map.entry(f.name.clone()).or_insert(f.param_count);
    }
    map
}

fn param_counts_by_index<'a>(functions: &[&'a MirFunction]) -> Vec<u32> {
    functions.iter().map(|f| f.param_count).collect()
}

/// C-3d thin floor: suite1/pilot value-stack height; underflow → MIR004.
pub fn verify_mir_stack_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_stack_floor_functions(module.functions.iter())
}

/// Same as [`verify_mir_stack_floor`] over an explicit function list (post C-3a unique).
pub fn verify_mir_stack_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    let funcs: Vec<&MirFunction> = functions.into_iter().collect();
    let callees = callee_param_counts(funcs.iter().copied());
    let by_index = param_counts_by_index(&funcs);
    for func in funcs {
        verify_function_stack_floor(func, &callees, &by_index)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir_types::{MirBlock, MirInstr};

    fn instr(op: MirOp) -> MirInstr {
        MirInstr {
            dest: None,
            op,
            span: None,
        }
    }

    fn flat_fn(name: &str, param_count: u32, ops: Vec<MirOp>) -> MirFunction {
        MirFunction {
            name: SmolStr::new(name),
            param_count,
            local_count: 0,
            entry: 0,
            blocks: vec![],
            instructions: ops.into_iter().map(instr).collect(),
            local_names: vec![],
            local_types: vec![],
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }
    }

    fn block_fn(name: &str, ops: Vec<MirOp>) -> MirFunction {
        MirFunction {
            name: SmolStr::new(name),
            param_count: 0,
            local_count: 0,
            entry: 0,
            blocks: vec![MirBlock {
                id: 0,
                instructions: ops.into_iter().map(instr).collect(),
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
    fn accepts_const_add_return() {
        let mir = MirModule {
            functions: vec![block_fn(
                "ok",
                vec![
                    MirOp::ConstI32(1),
                    MirOp::ConstI32(2),
                    MirOp::Add { kind: 0 },
                    MirOp::Return,
                ],
            )],
            ..Default::default()
        };
        verify_mir_stack_floor(&mir).expect("valid");
    }

    #[test]
    fn rejects_add_underflow() {
        let mir = MirModule {
            functions: vec![flat_fn(
                "bad_add",
                0,
                vec![MirOp::ConstI32(1), MirOp::Add { kind: 0 }, MirOp::Return],
            )],
            ..Default::default()
        };
        let err = verify_mir_stack_floor(&mir).expect_err("underflow");
        assert_eq!(err.code.as_deref(), Some("MIR004"));
        assert!(format!("{err}").contains("stack underflow"));
        assert!(format!("{err}").contains("Add"));
    }

    #[test]
    fn accepts_empty_return_nil_pad() {
        // mir-run pads Nil; CallHost;Return shells must not MIR004.
        let mir = MirModule {
            functions: vec![flat_fn("empty_ret", 0, vec![MirOp::Return])],
            ..Default::default()
        };
        verify_mir_stack_floor(&mir).expect("empty Return Nil pad");
    }

    #[test]
    fn rejects_store_local_underflow() {
        let mir = MirModule {
            functions: vec![flat_fn(
                "bad_store",
                0,
                vec![MirOp::StoreLocal(0), MirOp::Return],
            )],
            ..Default::default()
        };
        let err = verify_mir_stack_floor(&mir).expect_err("store underflow");
        assert_eq!(err.code.as_deref(), Some("MIR004"));
        assert!(format!("{err}").contains("StoreLocal"));
    }

    #[test]
    fn rejects_call_arity_underflow() {
        let callee = flat_fn("needs2", 2, vec![MirOp::ConstNil, MirOp::Return]);
        let caller = flat_fn(
            "main",
            0,
            vec![
                MirOp::Call(SmolStr::new("needs2")), // needs 2 args, height=0
                MirOp::Return,
            ],
        );
        let mir = MirModule {
            functions: vec![caller, callee],
            ..Default::default()
        };
        let err = verify_mir_stack_floor(&mir).expect_err("call underflow");
        assert_eq!(err.code.as_deref(), Some("MIR004"));
        assert!(format!("{err}").contains("Call"));
    }

    #[test]
    fn accepts_known_call_arity() {
        let callee = flat_fn("needs1", 1, vec![MirOp::ConstNil, MirOp::Return]);
        let caller = flat_fn(
            "main",
            0,
            vec![
                MirOp::ConstI32(1),
                MirOp::Call(SmolStr::new("needs1")),
                MirOp::Return,
            ],
        );
        let mir = MirModule {
            functions: vec![caller, callee],
            ..Default::default()
        };
        verify_mir_stack_floor(&mir).expect("call ok");
    }
}
