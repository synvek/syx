//! SYX-ARCH-003: single MirOp stack-effect table (P1-1a).
//!
//! Call sites: `mir_stack_floor` and isomorphic per-op stack floors.
//! `None` = skip / abandon stream (CallHost, unknown Call, Return handled inline).

use crate::mir_types::MirOp;
use indexmap::IndexMap;
use smol_str::SmolStr;

/// pops / pushes for a trackable op.
///
/// Aligns mir-run / historical `pilot_stack_effect` (Print Δ=0 net via (1,1)).
pub fn mir_op_stack_effect(
    op: &MirOp,
    callees: &IndexMap<SmolStr, u32>,
    by_index: &[u32],
) -> Option<(u32, u32)> {
    match op {
        MirOp::ConstI32(_)
        | MirOp::ConstStr(_)
        | MirOp::ConstBool(_)
        | MirOp::ConstNil
        | MirOp::LoadLocal(_)
        | MirOp::LoadGlobal(_) => Some((0, 1)),
        MirOp::StoreLocal(_)
        | MirOp::StoreGlobal(_)
        | MirOp::Pop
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
        | MirOp::OpaqueValueEq
        | MirOp::BitAnd { .. }
        | MirOp::BitOr { .. }
        | MirOp::BitXor { .. }
        | MirOp::Shl { .. }
        | MirOp::Shr { .. } => Some((2, 1)),
        MirOp::ArraySet | MirOp::ObjectSet => Some((3, 1)),
        MirOp::Print
        | MirOp::ToStr
        | MirOp::Not
        | MirOp::Neg { .. }
        | MirOp::BitNot { .. }
        | MirOp::NumericCast { .. }
        | MirOp::ArrSorted
        | MirOp::MakeIterator
        | MirOp::ActorRegister
        | MirOp::TaskJoin
        | MirOp::AwaitSuspend { .. }
        | MirOp::IteratorNext
        | MirOp::CallClosure => Some((1, 1)),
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
}
