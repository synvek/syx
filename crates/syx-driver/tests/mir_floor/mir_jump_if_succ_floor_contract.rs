//! MIR mid-block JumpIfFalse/JumpIfNil successor floor fail-closed (MIR084).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_jump_if_succ_floor, MirBlock, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("jump_if_succ_floor"),
        decls: vec![],
    }
}

fn instr(op: MirOp) -> MirInstr {
    MirInstr {
        dest: None,
        op,
        span: None,
    }
}

fn blocked(name: &str, blocks: Vec<MirBlock>) -> MirFunction {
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
fn rejects_mid_jump_if_false_not_in_successors() {
    let mir = MirModule {
        functions: vec![blocked(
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
    assert_eq!(err.code.as_deref(), Some("MIR084"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("JumpIfFalse(2)") && text.contains("C-3ci") && text.contains("successors"),
        "{text}"
    );
}

#[test]
fn rejects_mid_jump_if_nil_not_in_successors() {
    let mir = MirModule {
        functions: vec![blocked(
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
    assert_eq!(err.code.as_deref(), Some("MIR084"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("JumpIfNil(2)") && text.contains("C-3ci"), "{text}");
}

#[test]
fn mid_jump_if_false_in_successors_ok() {
    let mir = MirModule {
        functions: vec![blocked(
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
    verify_mir_jump_if_succ_floor(&mir).expect("ok");
}

#[test]
fn no_jump_if_ok() {
    let mir = MirModule {
        functions: vec![blocked(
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
fn compile_from_mir_rejects_missing_succ() {
    // ConstBool so C-3f branch floor passes; MIR084 is the intended fail.
    let mir = MirModule {
        functions: vec![blocked(
            "main",
            vec![
                MirBlock {
                    id: 0,
                    instructions: vec![
                        instr(MirOp::ConstBool(true)),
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
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR084 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR084"), "{err}");
}

#[test]
fn compile_from_mir_accepts_linked() {
    let mir = MirModule {
        functions: vec![blocked(
            "main",
            vec![
                MirBlock {
                    id: 0,
                    instructions: vec![
                        instr(MirOp::ConstBool(true)),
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
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_bind_result_succ() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");

    let unify = std::fs::read_to_string(root.join("crates/syx-driver/src/mir_unify.rs"))
        .expect("mir_unify.rs");
    let prev_u = unify
        .find("verify_mir_bind_result_succ_floor")
        .expect("bind-result-succ unify");
    let cur_u = unify
        .find("verify_mir_jump_if_succ_floor")
        .expect("jump-if-succ unify");
    assert!(
        cur_u > prev_u,
        "unify JumpIf succ floor must follow BindResult succ floor"
    );

    let codegen = std::fs::read_to_string(root.join("crates/syx-codegen/src/lib.rs"))
        .expect("codegen");
    let start = codegen
        .find("pub fn compile_from_mir_with_source")
        .expect("compile_from_mir_with_source");
    let after = &codegen[start + 1..];
    let rel = after.find("\n    pub fn ").unwrap_or(8000);
    let body = &codegen[start..start + 1 + rel];
    let prev_c = body
        .find("verify_mir_bind_result_succ_floor_functions")
        .expect("bind-result-succ codegen");
    let cur_c = body
        .find("verify_mir_jump_if_succ_floor_functions")
        .expect("jump-if-succ codegen");
    assert!(
        cur_c > prev_c,
        "codegen JumpIf succ floor must follow BindResult succ floor"
    );

    let api =
        std::fs::read_to_string(root.join("crates/syx-mir/src/mir_jump_if_succ_floor.rs"))
            .expect("mir_jump_if_succ_floor.rs");
    assert!(
        api.contains("MIR084")
            && api.contains("C-3ci")
            && api.contains("JumpIfFalse")
            && api.contains("JumpIfNil")
            && api.contains("verify_mir_jump_if_succ_floor")
            && api.contains("successors")
    );
}
