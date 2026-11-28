//! C-3af: MIR Dup stack-height floor fail-closed (MIR032).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_dup_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("dup_stack"),
        decls: vec![],
    }
}

fn flat_fn(name: &str, ops: Vec<MirOp>) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count: 0,
        local_count: 0,
        entry: 0,
        blocks: vec![],
        instructions: ops
            .into_iter()
            .map(|op| MirInstr {
                dest: None,
                op,
                span: None,
            })
            .collect(),
        local_names: vec![],
        local_types: vec![],
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

#[test]
fn rejects_dup_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::Dup, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_dup_stack_floor(&mir).expect_err("underflow");
    assert_eq!(err.code.as_deref(), Some("MIR032"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("Dup") && text.contains("C-3af") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn dup_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::Dup, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_dup_stack_floor(&mir).expect("ok");
}

#[test]
fn no_dup_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Return])],
        ..Default::default()
    };
    verify_mir_dup_stack_floor(&mir).expect("no Dup");
}

#[test]
fn empty_ok() {
    verify_mir_dup_stack_floor(&MirModule::default()).expect("empty");
}

#[test]
fn abandon_non_trackable() {
    // C-3cq: Pop is suite1 track-through; Catch remains abandon sentinel.
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::Dup, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_dup_stack_floor(&mir).expect("abandon");
}

#[test]
fn abandon_store_local_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::StoreLocal(0), MirOp::Dup, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_dup_stack_floor(&mir).expect("StoreLocal abandon");
}

#[test]
fn compile_from_mir_rejects_dup_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Dup, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("underflow via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR032"), "{err}");
}

#[test]
fn compile_from_mir_accepts_dup() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::ConstI32(1), MirOp::Dup, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_local_names_empty() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");

    let unify = std::fs::read_to_string(root.join("crates/syx-driver/src/mir_unify.rs"))
        .expect("mir_unify.rs");
    let names_u = unify
        .find("verify_mir_local_names_empty_floor")
        .expect("local-names-empty unify");
    let dup_u = unify
        .find("verify_mir_dup_stack_floor")
        .expect("dup-stack unify");
    assert!(
        dup_u > names_u,
        "unify dup-stack floor must follow local-names-empty floor"
    );

    let codegen = std::fs::read_to_string(root.join("crates/syx-codegen/src/lib.rs"))
        .expect("codegen");
    let start = codegen
        .find("pub fn compile_from_mir_with_source")
        .expect("compile_from_mir_with_source");
    let after = &codegen[start + 1..];
    let rel = after.find("\n    pub fn ").unwrap_or(5000);
    let body = &codegen[start..start + 1 + rel];
    let names_c = body
        .find("verify_mir_local_names_empty_floor_functions")
        .expect("local-names-empty codegen");
    let dup_c = body
        .find("verify_mir_dup_stack_floor_functions")
        .expect("dup-stack codegen");
    assert!(
        dup_c > names_c,
        "codegen dup-stack floor must follow local-names-empty floor"
    );

    let api = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_dup_stack_floor.rs"))
        .expect("mir_dup_stack_floor.rs");
    assert!(
        api.contains("MIR032")
            && api.contains("C-3af")
            && api.contains("Not a change to `is_suite1_pilot_mir_op`")
            && api.contains("Dup")
            && api.contains("verify_mir_dup_stack_floor")
    );
}
