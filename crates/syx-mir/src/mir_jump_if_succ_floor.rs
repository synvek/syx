//! C-3ci: thin MIR mid-block JumpIfFalse/JumpIfNil successor floor (fail-closed).
//! Not C-3w terminator-only Jump* · Not BindResult succ (MIR083) · Not AwaitPoll · Not BeginTry.
//!
//! Floor rules (MIR084):
//! - empty `blocks` / flat `instructions` only → OK (no successors metadata; abandon)
//! - for each non-empty block: any `JumpIfFalse(t)` / `JumpIfNil(t)` with `t ∉ successors` → MIR084
//! - targets ∈ successors / no JumpIf* → OK
//! - overlaps C-3w on terminator JumpIf* (dual gate OK); value is mid-block

use crate::mir_diag::mir_error;
use crate::mir_types::{MirFunction, MirInstr, MirModule, MirOp};
use smol_str::SmolStr;
use syx_diagnostics::SyxResult;

fn jump_if_succ_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("MIR jump-if-succ floor: {detail} in '{func_name}'; C-3ci"),
        "MIR084",
    )
}

fn jump_if_target(op: &MirOp) -> Option<(u32, &'static str)> {
    match op {
        MirOp::JumpIfFalse(t) => Some((*t, "JumpIfFalse")),
        MirOp::JumpIfNil(t) => Some((*t, "JumpIfNil")),
        _ => None,
    }
}

fn verify_block_jump_if_succ(
    func_name: &SmolStr,
    block_id: u32,
    instructions: &[MirInstr],
    successors: &[u32],
) -> SyxResult<()> {
    for instr in instructions {
        if let Some((t, label)) = jump_if_target(&instr.op) {
            if !successors.contains(&t) {
                return Err(jump_if_succ_error(
                    func_name,
                    &format!("{label}({t}) target not in successors of block {block_id}"),
                ));
            }
        }
    }
    Ok(())
}

fn verify_function_jump_if_succ_floor(func: &MirFunction) -> SyxResult<()> {
    if func.blocks.is_empty() {
        return Ok(());
    }
    for block in &func.blocks {
        if block.instructions.is_empty() {
            continue;
        }
        verify_block_jump_if_succ(
            &func.name,
            block.id,
            &block.instructions,
            &block.successors,
        )?;
    }
    Ok(())
}

/// C-3ci thin floor: `JumpIfFalse`/`JumpIfNil` targets must be in `block.successors`; else MIR084.
pub fn verify_mir_jump_if_succ_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_jump_if_succ_floor_functions(module.functions.iter())
}

/// Same as [`verify_mir_jump_if_succ_floor`] over an explicit function list.
pub fn verify_mir_jump_if_succ_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_jump_if_succ_floor(func)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir_types::MirBlock;

    fn instr(op: MirOp) -> MirInstr {
        MirInstr {
            dest: None,
            op,
            span: None,
        }
    }

    fn mk(name: &str, blocks: Vec<MirBlock>) -> MirFunction {
        MirFunction {
            name: SmolStr::new(name),
            param_count: 0,
            local_count: 0,
            entry: 0,
            blocks,
            instructions: vec![],
            local_names: vec![],
            local_types: vec![],
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }
    }

    fn flat(name: &str, ops: Vec<MirOp>) -> MirFunction {
        MirFunction {
            name: SmolStr::new(name),
            param_count: 0,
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

    #[test]
    fn empty_ok() {
        verify_mir_jump_if_succ_floor(&MirModule::default()).expect("empty");
    }

    #[test]
    fn flat_instructions_abandon_ok() {
        let mir = MirModule {
            functions: vec![flat(
                "main",
                vec![MirOp::JumpIfFalse(9), MirOp::Return],
            )],
            ..Default::default()
        };
        verify_mir_jump_if_succ_floor(&mir).expect("flat abandon");
    }

    #[test]
    fn mid_jump_if_false_in_successors_ok() {
        let mir = MirModule {
            functions: vec![mk(
                "ok",
                vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![
                            instr(MirOp::ConstI32(1)),
                            instr(MirOp::JumpIfFalse(1)),
                            instr(MirOp::Jump(2)),
                        ],
                        successors: vec![1, 2],
                    },
                    MirBlock {
                        id: 1,
                        instructions: vec![instr(MirOp::Return)],
                        successors: vec![],
                    },
                    MirBlock {
                        id: 2,
                        instructions: vec![instr(MirOp::Return)],
                        successors: vec![],
                    },
                ],
            )],
            ..Default::default()
        };
        verify_mir_jump_if_succ_floor(&mir).expect("linked");
    }

    #[test]
    fn mid_jump_if_false_missing_succ_mir084() {
        let mir = MirModule {
            functions: vec![mk(
                "bad",
                vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![
                            instr(MirOp::ConstI32(1)),
                            instr(MirOp::JumpIfFalse(2)),
                            instr(MirOp::Jump(1)),
                        ],
                        successors: vec![1],
                    },
                    MirBlock {
                        id: 1,
                        instructions: vec![instr(MirOp::Return)],
                        successors: vec![],
                    },
                    MirBlock {
                        id: 2,
                        instructions: vec![instr(MirOp::Return)],
                        successors: vec![],
                    },
                ],
            )],
            ..Default::default()
        };
        let err = verify_mir_jump_if_succ_floor(&mir).expect_err("missing succ");
        assert_eq!(err.code.as_deref(), Some("MIR084"));
        let text = format!("{err}");
        assert!(
            text.contains("JumpIfFalse(2)") && text.contains("C-3ci") && text.contains("successors"),
            "{text}"
        );
    }

    #[test]
    fn mid_jump_if_nil_missing_succ_mir084() {
        let mir = MirModule {
            functions: vec![mk(
                "bad",
                vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![
                            instr(MirOp::ConstNil),
                            instr(MirOp::JumpIfNil(2)),
                            instr(MirOp::Jump(1)),
                        ],
                        successors: vec![1],
                    },
                    MirBlock {
                        id: 1,
                        instructions: vec![instr(MirOp::Return)],
                        successors: vec![],
                    },
                    MirBlock {
                        id: 2,
                        instructions: vec![instr(MirOp::Return)],
                        successors: vec![],
                    },
                ],
            )],
            ..Default::default()
        };
        let err = verify_mir_jump_if_succ_floor(&mir).expect_err("JumpIfNil");
        assert_eq!(err.code.as_deref(), Some("MIR084"));
        let text = format!("{err}");
        assert!(text.contains("JumpIfNil(2)") && text.contains("C-3ci"), "{text}");
    }

    #[test]
    fn no_jump_if_ok() {
        let mir = MirModule {
            functions: vec![mk(
                "ok",
                vec![MirBlock {
                    id: 0,
                    instructions: vec![instr(MirOp::Return)],
                    successors: vec![],
                }],
            )],
            ..Default::default()
        };
        verify_mir_jump_if_succ_floor(&mir).expect("no JumpIf");
    }
}
