//! P1-1b: non-entry block stack underflows (full-block scan).

use smol_str::SmolStr;
use syx_mir::{verify_mir_stack_floor, MirBlock, MirFunction, MirInstr, MirModule, MirOp};

fn instr(op: MirOp) -> MirInstr {
    MirInstr {
        dest: None,
        op,
        span: None,
    }
}

#[test]
fn non_entry_dup_after_push_still_mir032() {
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
    assert!(!format!("{err}").contains("C-3"), "{err}");
}

#[test]
fn non_entry_array_build_underflow_mir017() {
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
