//! SYX-ARCH-003: shared jump-target helpers for successor floors (P1-1a).

use crate::mir_types::MirOp;

/// Terminator-style jump target: `Jump` / `JumpIfFalse` / `JumpIfNil`.
pub fn mir_op_jump_target(op: &MirOp) -> Option<u32> {
    match op {
        MirOp::Jump(t) | MirOp::JumpIfFalse(t) | MirOp::JumpIfNil(t) => Some(*t),
        _ => None,
    }
}

/// Conditional jump with a stable op label (mid-block MIR084).
pub fn mir_op_conditional_jump_target(op: &MirOp) -> Option<(u32, &'static str)> {
    match op {
        MirOp::JumpIfFalse(t) => Some((*t, "JumpIfFalse")),
        MirOp::JumpIfNil(t) => Some((*t, "JumpIfNil")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir_types::MirOp;

    #[test]
    fn jump_helpers() {
        assert_eq!(mir_op_jump_target(&MirOp::Jump(3)), Some(3));
        assert_eq!(mir_op_jump_target(&MirOp::JumpIfFalse(1)), Some(1));
        assert_eq!(mir_op_jump_target(&MirOp::Return), None);
        assert_eq!(
            mir_op_conditional_jump_target(&MirOp::JumpIfNil(2)),
            Some((2, "JumpIfNil"))
        );
        assert_eq!(mir_op_conditional_jump_target(&MirOp::Jump(0)), None);
    }
}
