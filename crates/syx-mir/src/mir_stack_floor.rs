//! P1-1b / SYX-ARCH-003: single MirOp value-stack height pass (fail-closed).
//!
//! Scans **every** basic block from height 0 (no cross-block φ). Stack Δ from
//! [`mir_op_stack_effect`]; underflow codes from [`mir_op_underflow_code`]
//! (default MIR004). Replaces former per-op `*_stack_floor` modules.

use crate::mir_diag::mir_error;
use crate::mir_op_effect::{mir_op_label, mir_op_stack_effect, mir_op_underflow_code};
use crate::mir_types::{is_suite1_pilot_mir_op, MirFunction, MirInstr, MirModule, MirOp};
use indexmap::IndexMap;
use smol_str::SmolStr;
use syx_diagnostics::SyxResult;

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
        let Some((pops, pushes)) = mir_op_stack_effect(op, callees, by_index) else {
            // e.g. Call(name) with unknown callee — abandon stream.
            return Ok(());
        };
        if height < pops as i32 {
            let code = mir_op_underflow_code(op).unwrap_or("MIR004");
            return Err(mir_error(
                format!(
                    "MIR stack floor: stack underflow before {} in '{}'; height={height} pops={pops}",
                    mir_op_label(op),
                    func_name
                ),
                code,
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
        // P1-1b: every block from height 0 (align former per-op / build floors).
        // No cross-block join φ — incoming height is not modeled.
        for block in &func.blocks {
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
        // First wins (unique path already collapsed conflicts).
        map.entry(f.name.clone()).or_insert(f.param_count);
    }
    map
}

fn param_counts_by_index<'a>(functions: &[&'a MirFunction]) -> Vec<u32> {
    functions.iter().map(|f| f.param_count).collect()
}

/// Single-pass suite1/pilot value-stack height; underflow → dedicated MIR0xx or MIR004.
pub fn verify_mir_stack_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_stack_floor_functions(module.functions.iter())
}

/// Same as [`verify_mir_stack_floor`] over an explicit function list (post unique-by-name).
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
        assert!(!format!("{err}").contains("C-3"));
    }

    #[test]
    fn accepts_empty_return_nil_pad() {
        let mir = MirModule {
            functions: vec![flat_fn("empty_ret", 0, vec![MirOp::Return])],
            ..Default::default()
        };
        verify_mir_stack_floor(&mir).expect("empty Return Nil pad");
    }

    #[test]
    fn rejects_dup_underflow_dedicated_code() {
        let mir = MirModule {
            functions: vec![flat_fn("bad_dup", 0, vec![MirOp::Dup, MirOp::Return])],
            ..Default::default()
        };
        let err = verify_mir_stack_floor(&mir).expect_err("dup underflow");
        assert_eq!(err.code.as_deref(), Some("MIR032"));
    }

    #[test]
    fn rejects_dup_underflow_in_non_entry_after_push() {
        let mir = MirModule {
            functions: vec![MirFunction {
                name: SmolStr::new("multi"),
                param_count: 0,
                local_count: 0,
                entry: 0,
                blocks: vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![instr(MirOp::Jump(1))],
                        successors: vec![1],
                    },
                    MirBlock {
                        id: 1,
                        instructions: vec![
                            instr(MirOp::ConstI32(1)),
                            instr(MirOp::JumpIfFalse(0)),
                            instr(MirOp::Dup),
                            instr(MirOp::Return),
                        ],
                        successors: vec![],
                    },
                ],
                instructions: vec![],
                local_names: vec![],
                local_types: vec![],
                init_body_pc: 0,
                init_wrap_pc: 0,
                owner_module: None,
            }],
            ..Default::default()
        };
        let err = verify_mir_stack_floor(&mir).expect_err("non-entry Dup");
        assert_eq!(err.code.as_deref(), Some("MIR032"), "{err}");
    }

    #[test]
    fn rejects_build_underflow_in_non_entry() {
        let mir = MirModule {
            functions: vec![MirFunction {
                name: SmolStr::new("build_ne"),
                param_count: 0,
                local_count: 0,
                entry: 0,
                blocks: vec![
                    MirBlock {
                        id: 0,
                        instructions: vec![instr(MirOp::Jump(1))],
                        successors: vec![1],
                    },
                    MirBlock {
                        id: 1,
                        instructions: vec![
                            instr(MirOp::ConstI32(1)),
                            instr(MirOp::ArrayBuild(2)),
                            instr(MirOp::Return),
                        ],
                        successors: vec![],
                    },
                ],
                instructions: vec![],
                local_names: vec![],
                local_types: vec![],
                init_body_pc: 0,
                init_wrap_pc: 0,
                owner_module: None,
            }],
            ..Default::default()
        };
        let err = verify_mir_stack_floor(&mir).expect_err("non-entry Build");
        assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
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
                MirOp::Call(SmolStr::new("needs2")),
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
