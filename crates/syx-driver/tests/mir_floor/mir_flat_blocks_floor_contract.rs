//! MIR flat↔blocks instruction-count floor fail-closed (MIR022).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_flat_blocks_floor, MirBlock, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("flat_blocks"),
        decls: vec![],
    }
}

fn ret() -> MirInstr {
    MirInstr {
        dest: None,
        op: MirOp::Return,
        span: None,
    }
}

fn mk(name: &str, blocks: Vec<MirBlock>, instructions: Vec<MirInstr>) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count: 0,
        local_count: 0,
        entry: 0,
        blocks,
        instructions,
        local_names: vec![],
        local_types: vec![],
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

#[test]
fn rejects_count_mismatch() {
    let mir = MirModule {
        functions: vec![mk(
            "bad",
            vec![
                MirBlock {
                    id: 0,
                    instructions: vec![ret()],
                    successors: vec![],
                },
                MirBlock {
                    id: 1,
                    instructions: vec![ret()],
                    successors: vec![],
                },
            ],
            vec![ret()],
        )],
        ..Default::default()
    };
    let err = verify_mir_flat_blocks_floor(&mir).expect_err("mismatch");
    assert_eq!(err.code.as_deref(), Some("MIR022"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("sum(block.instructions)")
            && text.contains("instructions.len()"),
        "{text}"
    );
}

#[test]
fn equal_len_ok() {
    let mir = MirModule {
        functions: vec![mk(
            "ok",
            vec![
                MirBlock {
                    id: 0,
                    instructions: vec![ret()],
                    successors: vec![],
                },
                MirBlock {
                    id: 1,
                    instructions: vec![ret()],
                    successors: vec![],
                },
            ],
            vec![ret(), ret()],
        )],
        ..Default::default()
    };
    verify_mir_flat_blocks_floor(&mir).expect("equal");
}

#[test]
fn empty_blocks_ok() {
    let mir = MirModule {
        functions: vec![mk("main", vec![], vec![ret()])],
        ..Default::default()
    };
    verify_mir_flat_blocks_floor(&mir).expect("empty blocks");
}

#[test]
fn empty_flat_ok() {
    let mir = MirModule {
        functions: vec![mk(
            "main",
            vec![MirBlock {
                id: 0,
                instructions: vec![ret()],
                successors: vec![],
            }],
            vec![],
        )],
        ..Default::default()
    };
    verify_mir_flat_blocks_floor(&mir).expect("empty flat");
}

#[test]
fn empty_module_ok() {
    verify_mir_flat_blocks_floor(&MirModule::default()).expect("empty");
}

#[test]
fn compile_from_mir_rejects_mismatch() {
    let mir = MirModule {
        functions: vec![mk(
            "main",
            vec![
                MirBlock {
                    id: 0,
                    instructions: vec![ret()],
                    successors: vec![],
                },
                MirBlock {
                    id: 1,
                    instructions: vec![ret()],
                    successors: vec![],
                },
            ],
            vec![ret()],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("mismatch via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR022"), "{err}");
}

#[test]
fn compile_from_mir_accepts_empty_blocks() {
    let mir = MirModule {
        functions: vec![mk("main", vec![], vec![ret()])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_block_id() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(
        facade.contains("verify_mir_layout_floor"),
        "verify_mir must sequence verify_mir_layout_floor"
    );
}
