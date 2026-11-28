//! C-3ah: MIR Not stack-height floor fail-closed (MIR034).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_not_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("c3ah"),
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
fn c3ah_rejects_not_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::Not, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_not_stack_floor(&mir).expect_err("underflow");
    assert_eq!(err.code.as_deref(), Some("MIR034"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("before Not") && text.contains("C-3ah") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn c3ah_not_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstBool(true), MirOp::Not, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_not_stack_floor(&mir).expect("ok");
}

#[test]
fn c3ah_no_not_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Return])],
        ..Default::default()
    };
    verify_mir_not_stack_floor(&mir).expect("no Not");
}

#[test]
fn c3ah_empty_ok() {
    verify_mir_not_stack_floor(&MirModule::default()).expect("empty");
}

#[test]
fn c3ah_abandon_non_trackable() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            // C-3cs: ToStr is suite1 track-through; Catch remains abandon sentinel.
            vec![MirOp::Catch, MirOp::Not, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_not_stack_floor(&mir).expect("abandon");
}

#[test]
fn c3ah_abandon_store_local_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::StoreLocal(0), MirOp::Not, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_not_stack_floor(&mir).expect("StoreLocal abandon");
}

#[test]
fn c3ah_compile_from_mir_rejects_not_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Not, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("underflow via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR034"), "{err}");
}

#[test]
fn c3ah_compile_from_mir_accepts_not() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::ConstBool(true), MirOp::Not, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn c3ah_hooks_after_tostr_stack() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");

    let unify = std::fs::read_to_string(root.join("crates/syx-driver/src/mir_unify.rs"))
        .expect("mir_unify.rs");
    let tostr_u = unify
        .find("verify_mir_tostr_stack_floor")
        .expect("tostr-stack unify");
    let not_u = unify
        .find("verify_mir_not_stack_floor")
        .expect("not-stack unify");
    assert!(
        not_u > tostr_u,
        "unify not-stack floor must follow tostr-stack floor"
    );

    let codegen = std::fs::read_to_string(root.join("crates/syx-codegen/src/lib.rs"))
        .expect("codegen");
    let start = codegen
        .find("pub fn compile_from_mir_with_source")
        .expect("compile_from_mir_with_source");
    let after = &codegen[start + 1..];
    let rel = after.find("\n    pub fn ").unwrap_or(5000);
    let body = &codegen[start..start + 1 + rel];
    let tostr_c = body
        .find("verify_mir_tostr_stack_floor_functions")
        .expect("tostr-stack codegen");
    let not_c = body
        .find("verify_mir_not_stack_floor_functions")
        .expect("not-stack codegen");
    assert!(
        not_c > tostr_c,
        "codegen not-stack floor must follow tostr-stack floor"
    );

    let api = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_not_stack_floor.rs"))
        .expect("mir_not_stack_floor.rs");
    assert!(
        api.contains("MIR034")
            && api.contains("C-3ah")
            && api.contains("Not a change to `is_suite1_pilot_mir_op`")
            && api.contains("verify_mir_not_stack_floor")
            && api.contains("MirOp::Not")
    );
}
