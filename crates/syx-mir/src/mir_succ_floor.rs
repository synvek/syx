//! P1-1c: unified successor floors (term / unique / JumpIf* / BindResult / BeginTry).
//!
//! Codes: MIR023 (term), MIR028 (unique), MIR084 (JumpIf*), MIR083 (BindResult), MIR085 (BeginTry).

use crate::mir_diag::mir_error;
use crate::mir_types::{MirFunction, MirModule, MirOp};
use indexmap::IndexSet;
use smol_str::SmolStr;
use syx_diagnostics::SyxResult;

fn succ_error(
    _kind: &str,
    func_name: &SmolStr,
    detail: &str,
    code: &str,
) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("internal compiler error: {detail} in '{func_name}'"),
        code,
    )
}

fn verify_function_succ(func: &MirFunction) -> SyxResult<()> {
    if func.blocks.is_empty() {
        return Ok(());
    }
    for block in &func.blocks {
        // MIR028: unique successors
        if !block.successors.is_empty() {
            let uniq: IndexSet<u32> = block.successors.iter().copied().collect();
            if uniq.len() != block.successors.len() {
                return Err(succ_error(
                    "succ-unique",
                    &func.name,
                    &format!(
                        "duplicate successors in MirBlock.id={} (unique {}, len {})",
                        block.id,
                        uniq.len(),
                        block.successors.len()
                    ),
                    "MIR028",
                ));
            }
        }
        if block.instructions.is_empty() {
            continue;
        }
        // Collect explicit edge targets from jump-like ops in this block.
        let mut edge_targets: IndexSet<u32> = IndexSet::new();
        // MIR023: terminator Jump*/JumpIf* target ∈ successors
        if let Some(last) = block.instructions.last() {
            if let Some(t) = crate::mir_op_jump_target(&last.op) {
                if !block.successors.contains(&t) {
                    return Err(succ_error(
                        "succ-term",
                        &func.name,
                        &format!(
                            "terminator jump target {t} not in successors of block {}",
                            block.id
                        ),
                        "MIR023",
                    ));
                }
            }
        }
        for instr in &block.instructions {
            if let Some(t) = crate::mir_op_jump_target(&instr.op) {
                edge_targets.insert(t);
            }
            // MIR084: any JumpIfFalse/JumpIfNil
            if let Some((t, label)) = crate::mir_op_conditional_jump_target(&instr.op) {
                edge_targets.insert(t);
                if !block.successors.contains(&t) {
                    return Err(succ_error(
                        "jump-if-succ",
                        &func.name,
                        &format!(
                            "{label}({t}) target not in successors of block {}",
                            block.id
                        ),
                        "MIR084",
                    ));
                }
            }
            // MIR083: BindResult
            if let MirOp::BindResult(t) = instr.op {
                edge_targets.insert(t);
                if !block.successors.contains(&t) {
                    return Err(succ_error(
                        "bind-result-succ",
                        &func.name,
                        &format!(
                            "BindResult({t}) target not in successors of block {}",
                            block.id
                        ),
                        "MIR083",
                    ));
                }
            }
            // MIR085: BeginTry
            if let MirOp::BeginTry(t) = instr.op {
                edge_targets.insert(t);
                if !block.successors.contains(&t) {
                    return Err(succ_error(
                        "begin-try-succ",
                        &func.name,
                        &format!(
                            "BeginTry({t}) target not in successors of block {}",
                            block.id
                        ),
                        "MIR085",
                    ));
                }
            }
        }
        // Conditional-jump blocks must not rely on silent fallthrough —
        // every linked successor needs an explicit Jump / JumpIf* edge.
        let has_cond = block
            .instructions
            .iter()
            .any(|i| crate::mir_op_conditional_jump_target(&i.op).is_some());
        if has_cond {
            for &succ in &block.successors {
                if !edge_targets.contains(&succ) {
                    return Err(succ_error(
                        "succ-edge",
                        &func.name,
                        &format!(
                            "successor {succ} has no matching jump edge in block {}",
                            block.id
                        ),
                        "MIR023",
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Unified successor floor (P1-1c).
pub fn verify_mir_succ_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_succ_floor_functions(module.functions.iter())
}

pub fn verify_mir_succ_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_succ(func)?;
    }
    Ok(())
}

// Compatibility aliases (same body) for any residual call sites during migration.
pub fn verify_mir_succ_term_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_succ_floor(module)
}
pub fn verify_mir_succ_term_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    verify_mir_succ_floor_functions(functions)
}
pub fn verify_mir_succ_unique_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_succ_floor(module)
}
pub fn verify_mir_succ_unique_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    verify_mir_succ_floor_functions(functions)
}
pub fn verify_mir_jump_if_succ_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_succ_floor(module)
}
pub fn verify_mir_jump_if_succ_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    verify_mir_succ_floor_functions(functions)
}
pub fn verify_mir_bind_result_succ_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_succ_floor(module)
}
pub fn verify_mir_bind_result_succ_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    verify_mir_succ_floor_functions(functions)
}
pub fn verify_mir_begin_try_succ_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_succ_floor(module)
}
pub fn verify_mir_begin_try_succ_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    verify_mir_succ_floor_functions(functions)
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

    #[test]
    fn empty_ok() {
        verify_mir_succ_floor(&MirModule::default()).expect("empty");
    }

    #[test]
    fn term_missing_succ_mir023() {
        let mir = MirModule {
            functions: vec![mk(
                "bad",
                vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![instr(MirOp::Jump(1))],
                        successors: vec![],
                    },
                    MirBlock {
                        id: 1,
                        instructions: vec![instr(MirOp::Return)],
                        successors: vec![],
                    },
                ],
            )],
            ..Default::default()
        };
        let err = verify_mir_succ_floor(&mir).expect_err("MIR023");
        assert_eq!(err.code.as_deref(), Some("MIR023"));
        assert!(!format!("{err}").contains(concat!("C-", "3")));
    }

    #[test]
    fn dup_succ_mir028() {
        let mir = MirModule {
            functions: vec![mk(
                "bad",
                vec![MirBlock {
                    id: 0,
                    instructions: vec![instr(MirOp::Return)],
                    successors: vec![1, 1],
                }],
            )],
            ..Default::default()
        };
        let err = verify_mir_succ_floor(&mir).expect_err("MIR028");
        assert_eq!(err.code.as_deref(), Some("MIR028"));
    }

    #[test]
    fn mid_jump_if_mir084() {
        let mir = MirModule {
            functions: vec![mk(
                "bad",
                vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![
                            instr(MirOp::ConstBool(true)),
                            instr(MirOp::JumpIfFalse(2)),
                            instr(MirOp::Return),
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
        let err = verify_mir_succ_floor(&mir).expect_err("MIR084");
        assert_eq!(err.code.as_deref(), Some("MIR084"));
    }

    #[test]
    fn cond_succ_without_jump_edge_mir023() {
        // Linked body successor but only JumpIfFalse(exit) — missing Jump(body).
        let mir = MirModule {
            functions: vec![mk(
                "fallthrough",
                vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![
                            instr(MirOp::ConstBool(true)),
                            instr(MirOp::JumpIfFalse(2)),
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
        let err = verify_mir_succ_floor(&mir).expect_err("MIR023 succ-edge");
        assert_eq!(err.code.as_deref(), Some("MIR023"));
        assert!(format!("{err}").contains("no matching jump edge"));
    }
}
