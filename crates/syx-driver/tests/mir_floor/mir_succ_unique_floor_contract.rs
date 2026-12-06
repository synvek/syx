//! MIR MirBlock.successors uniqueness floor fail-closed (MIR028).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_succ_unique_floor, MirBlock, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("succ_unique"),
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

fn fn_with_blocks(name: &str, blocks: Vec<MirBlock>) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count: 0,
        local_count: 0,
        entry: 0,
        blocks,
        instructions: vec![ret()],
        local_names: vec![],
        local_types: vec![],
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

#[test]
fn rejects_duplicate_successors() {
    let mir = MirModule {
        functions: vec![fn_with_blocks(
            "bad",
            vec![MirBlock {
                id: 0,
                instructions: vec![ret()],
                successors: vec![1, 1],
            }],
        )],
        ..Default::default()
    };
    let err = verify_mir_succ_unique_floor(&mir).expect_err("dup");
    assert_eq!(err.code.as_deref(), Some("MIR028"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("duplicate") && text.contains("successors"),
        "{text}"
    );
}

#[test]
fn unique_ok() {
    let mir = MirModule {
        functions: vec![fn_with_blocks(
            "ok",
            vec![MirBlock {
                id: 0,
                instructions: vec![ret()],
                successors: vec![1, 2],
            }],
        )],
        ..Default::default()
    };
    verify_mir_succ_unique_floor(&mir).expect("unique");
}

#[test]
fn empty_successors_ok() {
    let mir = MirModule {
        functions: vec![fn_with_blocks(
            "ok",
            vec![MirBlock {
                id: 0,
                instructions: vec![ret()],
                successors: vec![],
            }],
        )],
        ..Default::default()
    };
    verify_mir_succ_unique_floor(&mir).expect("empty succ");
}

#[test]
fn empty_blocks_ok() {
    let mir = MirModule {
        functions: vec![fn_with_blocks("main", vec![])],
        ..Default::default()
    };
    verify_mir_succ_unique_floor(&mir).expect("empty blocks");
}

#[test]
fn empty_module_ok() {
    verify_mir_succ_unique_floor(&MirModule::default()).expect("empty");
}

#[test]
fn compile_from_mir_rejects_dup() {
    // Return + extra edges OK for MIR023; dup edges → MIR028.
    // flat↔blocks counts match (MIR022).
    let mir = MirModule {
        functions: vec![MirFunction {
            name: SmolStr::new("main"),
            param_count: 0,
            local_count: 0,
            entry: 0,
            blocks: vec![MirBlock {
                id: 0,
                instructions: vec![ret()],
                successors: vec![0, 0],
            }],
            instructions: vec![ret()],
            local_names: vec![],
            local_types: vec![],
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("dup via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR028"), "{err}");
}

#[test]
fn compile_from_mir_accepts_unique() {
    let mir = MirModule {
        functions: vec![fn_with_blocks(
            "main",
            vec![MirBlock {
                id: 0,
                instructions: vec![ret()],
                successors: vec![],
            }],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_module_names() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(
        facade.contains("verify_mir_succ_floor"),
        "verify_mir must sequence verify_mir_succ_floor"
    );
}
