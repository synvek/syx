//! MIR local_types empty-string-slot floor fail-closed (MIR030).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_local_types_empty_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("local_types_empty"),
        decls: vec![],
    }
}

fn flat_fn(name: &str, local_count: u32, local_types: Vec<SmolStr>) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count: 0,
        local_count,
        entry: 0,
        blocks: vec![],
        instructions: vec![MirInstr {
            dest: None,
            op: MirOp::Return,
            span: None,
        }],
        local_names: vec![],
        local_types,
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

#[test]
fn rejects_empty_slot() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            2,
            vec![SmolStr::new("Unknown"), SmolStr::new("")],
        )],
        ..Default::default()
    };
    let err = verify_mir_local_types_empty_floor(&mir).expect_err("empty slot");
    assert_eq!(err.code.as_deref(), Some("MIR030"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("empty") && text.contains("local_types"),
        "{text}"
    );
}

#[test]
fn unknown_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            2,
            vec![SmolStr::new("Unknown"), SmolStr::new("Int")],
        )],
        ..Default::default()
    };
    verify_mir_local_types_empty_floor(&mir).expect("sentinels");
}

#[test]
fn empty_vector_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("ok", 2, vec![])],
        ..Default::default()
    };
    verify_mir_local_types_empty_floor(&mir).expect("stripped");
}

#[test]
fn empty_module_ok() {
    verify_mir_local_types_empty_floor(&MirModule::default()).expect("empty");
}

#[test]
fn compile_from_mir_rejects_empty_slot() {
    // len == local_count so MIR018 passes; empty slot → MIR030.
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            1,
            vec![SmolStr::new("")],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("empty slot via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR030"), "{err}");
}

#[test]
fn compile_from_mir_accepts_unknown() {
    let mir = MirModule {
        functions: vec![flat_fn("main", 1, vec![SmolStr::new("Unknown")])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_aot_export_unique() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(
        facade.contains("verify_mir_local_meta_floor"),
        "verify_mir must sequence verify_mir_local_meta_floor"
    );
}
