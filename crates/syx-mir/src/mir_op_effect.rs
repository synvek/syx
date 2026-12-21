//! SYX-ARCH-003: MirOp stack-effect + underflow diagnostic code SSOT (P1-1a/b).
//!
//! Call sites: unified `mir_stack_floor` (single pass). `None` stack effect =
//! skip / abandon stream (CallHost, unknown Call, Return handled inline).

use crate::mir_types::MirOp;
use indexmap::IndexMap;
use smol_str::SmolStr;

/// pops / pushes for a trackable op.
///
/// Print is consume-only `(1, 0)` — matches VM / mir-run (do not re-push).
pub fn mir_op_stack_effect(
    op: &MirOp,
    callees: &IndexMap<SmolStr, u32>,
    by_index: &[u32],
) -> Option<(u32, u32)> {
    match op {
        MirOp::ConstI32(_)
        | MirOp::ConstNumeric { .. }
        | MirOp::ConstNumeric128 { .. }
        | MirOp::ConstStr(_)
        | MirOp::ConstBool(_)
        | MirOp::ConstNil
        | MirOp::LoadLocal(_)
        | MirOp::LoadGlobal(_) => Some((0, 1)),
        MirOp::StoreLocal(_)
        | MirOp::StoreGlobal(_)
        | MirOp::Pop
        | MirOp::Print
        | MirOp::Throw
        | MirOp::ReturnErr => Some((1, 0)),
        // Peek + push copy: need ≥1, net +1 → (1, 2).
        MirOp::Dup => Some((1, 2)),
        MirOp::Add { .. }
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
        | MirOp::And
        | MirOp::Or
        | MirOp::ConcatStr
        | MirOp::ValueEq
        | MirOp::ValueNe
        | MirOp::RefEq
        | MirOp::RefNe
        | MirOp::ArrayGet
        | MirOp::ObjectGet
        | MirOp::FieldGet
        | MirOp::OpaqueValueEq
        | MirOp::BitAnd { .. }
        | MirOp::BitOr { .. }
        | MirOp::BitXor { .. }
        | MirOp::Shl { .. }
        | MirOp::Shr { .. } => Some((2, 1)),
        MirOp::ArraySet | MirOp::ObjectSet => Some((3, 1)),
        MirOp::ToStr
        | MirOp::Not
        | MirOp::Neg { .. }
        | MirOp::BitNot { .. }
        | MirOp::NumericCast { .. }
        | MirOp::ArrSorted
        | MirOp::MakeIterator
        | MirOp::ActorRegister
        | MirOp::TaskJoin
        | MirOp::AwaitSuspend { .. }
        | MirOp::IteratorNext => Some((1, 1)),
        MirOp::CallClosure(argc) => Some((argc.saturating_add(1), 1)),
        MirOp::Jump(_) | MirOp::AwaitPoll => Some((0, 0)),
        MirOp::JumpIfFalse(_) => Some((1, 0)),
        // VM/JIT: pop to test; nil edge jumps; non-nil fallthrough restores the value.
        MirOp::JumpIfNil(_) => Some((1, 1)),
        // Return handled in verify_instr_stream (mir-run Nil pad when empty).
        MirOp::Return => None,
        MirOp::Call(name)
        | MirOp::ActorCall(name)
        | MirOp::ActorSend(name)
        | MirOp::TaskSpawn(name)
        | MirOp::CallSuper(name) => match callees.get(name) {
            Some(&n) => Some((n, 1)),
            None => None,
        },
        MirOp::CallWitness(_, method) => by_index.get(*method as usize).copied().map(|n| (n, 1)),
        MirOp::CallIndirect(n) => Some((*n + 1, 1)),
        MirOp::MakeClosure(_, cap) => Some((*cap, 1)),
        MirOp::ArrayBuild(n) | MirOp::SetBuild(n) => Some((*n, 1)),
        MirOp::DictBuild(n) => Some((n.saturating_mul(2), 1)),
        MirOp::CallHost(_) => None,
        _ => None,
    }
}

/// Dedicated MIR diagnostic code for pilot underflow, or `None` → use `MIR004`.
///
/// P1-1b SSOT: formerly inlined in `mir_stack_floor` / per-op floors.
pub fn mir_op_underflow_code(op: &MirOp) -> Option<&'static str> {
    match op {
        MirOp::StoreGlobal(_) => Some("MIR063"),
        MirOp::Pop => Some("MIR024"),
        MirOp::Throw => Some("MIR070"),
        MirOp::ReturnErr => Some("MIR071"),
        MirOp::JumpIfNil(_) => Some("MIR074"),
        MirOp::ActorCall(_) => Some("MIR075"),
        MirOp::ActorSend(_) => Some("MIR072"),
        MirOp::TaskSpawn(_) => Some("MIR073"),
        MirOp::CallSuper(_) => Some("MIR078"),
        MirOp::CallWitness(_, _) => Some("MIR077"),
        MirOp::CallIndirect(_) => Some("MIR065"),
        MirOp::MakeClosure(_, _) => Some("MIR038"),
        MirOp::ArrayBuild(_) | MirOp::DictBuild(_) | MirOp::SetBuild(_) => Some("MIR017"),
        MirOp::Dup => Some("MIR032"),
        MirOp::ToStr => Some("MIR033"),
        MirOp::Not => Some("MIR034"),
        MirOp::Neg { .. } => Some("MIR035"),
        MirOp::BitNot { .. } => Some("MIR036"),
        MirOp::NumericCast { .. } => Some("MIR037"),
        MirOp::ArrSorted => Some("MIR064"),
        MirOp::MakeIterator => Some("MIR067"),
        MirOp::ActorRegister => Some("MIR066"),
        MirOp::TaskJoin => Some("MIR068"),
        MirOp::AwaitSuspend { .. } => Some("MIR069"),
        MirOp::IteratorNext => Some("MIR076"),
        MirOp::CallClosure(_) => Some("MIR079"),
        MirOp::Mod { .. } => Some("MIR044"),
        MirOp::Eq => Some("MIR045"),
        MirOp::Ne => Some("MIR046"),
        MirOp::Lt { .. } => Some("MIR047"),
        MirOp::Le { .. } => Some("MIR048"),
        MirOp::Gt { .. } => Some("MIR049"),
        MirOp::Ge { .. } => Some("MIR050"),
        MirOp::And => Some("MIR051"),
        MirOp::Or => Some("MIR052"),
        MirOp::ConcatStr => Some("MIR053"),
        MirOp::ValueEq => Some("MIR054"),
        MirOp::ValueNe => Some("MIR055"),
        MirOp::RefEq => Some("MIR056"),
        MirOp::RefNe => Some("MIR057"),
        MirOp::ArrayGet => Some("MIR058"),
        MirOp::ObjectGet | MirOp::FieldGet => Some("MIR059"),
        MirOp::OpaqueValueEq => Some("MIR062"),
        MirOp::BitAnd { .. } => Some("MIR039"),
        MirOp::BitOr { .. } => Some("MIR040"),
        MirOp::BitXor { .. } => Some("MIR041"),
        MirOp::Shl { .. } => Some("MIR042"),
        MirOp::Shr { .. } => Some("MIR043"),
        MirOp::ArraySet => Some("MIR060"),
        MirOp::ObjectSet => Some("MIR061"),
        _ => None,
    }
}

/// Short label for underflow diagnostics.
pub fn mir_op_label(op: &MirOp) -> &'static str {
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
        MirOp::FieldGet => "FieldGet",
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
        MirOp::CallClosure(_) => "CallClosure",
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir_types::MirOp;

    #[test]
    fn stack_effect_samples() {
        let callees = IndexMap::new();
        let by_index: &[u32] = &[];
        assert_eq!(
            mir_op_stack_effect(&MirOp::Dup, &callees, by_index),
            Some((1, 2))
        );
        assert_eq!(
            mir_op_stack_effect(&MirOp::And, &callees, by_index),
            Some((2, 1))
        );
        assert_eq!(
            mir_op_stack_effect(&MirOp::Pop, &callees, by_index),
            Some((1, 0))
        );
        assert_eq!(
            mir_op_stack_effect(&MirOp::ConstI32(0), &callees, by_index),
            Some((0, 1))
        );
        assert_eq!(
            mir_op_stack_effect(&MirOp::Return, &callees, by_index),
            None
        );
    }

    #[test]
    fn underflow_code_samples() {
        assert_eq!(mir_op_underflow_code(&MirOp::Dup), Some("MIR032"));
        assert_eq!(mir_op_underflow_code(&MirOp::Pop), Some("MIR024"));
        assert_eq!(mir_op_underflow_code(&MirOp::And), Some("MIR051"));
        assert_eq!(mir_op_underflow_code(&MirOp::ArrayBuild(3)), Some("MIR017"));
        assert_eq!(mir_op_underflow_code(&MirOp::Add { kind: 0 }), None);
        assert_eq!(mir_op_underflow_code(&MirOp::StoreLocal(0)), None);
    }
}
