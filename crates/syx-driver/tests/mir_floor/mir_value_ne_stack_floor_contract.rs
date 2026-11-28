//! C-3bc: MIR ValueNe stack-height floor fail-closed (MIR055).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_value_ne_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("c3bc"),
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
fn c3bc_rejects_value_ne_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::ValueNe, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_value_ne_stack_floor(&mir).expect_err("underflow");
    assert_eq!(err.code.as_deref(), Some("MIR055"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("before ValueNe") && text.contains("C-3bc") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn c3bc_rejects_value_ne_single_value() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::ConstI32(1), MirOp::ValueNe, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_value_ne_stack_floor(&mir).expect_err("single");
    assert_eq!(err.code.as_deref(), Some("MIR055"), "{err}");
}

#[test]
fn c3bc_value_ne_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ValueNe,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_value_ne_stack_floor(&mir).expect("ok");
}

#[test]
fn c3bc_no_value_ne_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Return])],
        ..Default::default()
    };
    verify_mir_value_ne_stack_floor(&mir).expect("no ValueNe");
}

#[test]
fn c3bc_empty_ok() {
    verify_mir_value_ne_stack_floor(&MirModule::default()).expect("empty");
}

#[test]
fn c3bc_abandon_non_trackable() {
    // Catch abandon (RefEq entered suite1 in C-3dj; cannot use as sentinel).
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::Catch,
                MirOp::ValueNe,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_value_ne_stack_floor(&mir).expect("abandon");
}

#[test]
fn c3bc_abandon_store_local_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::StoreLocal(0),
                MirOp::ValueNe,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_value_ne_stack_floor(&mir).expect("StoreLocal abandon");
}

#[test]
fn c3bc_compile_from_mir_rejects_value_ne_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::ValueNe, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("underflow via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR055"), "{err}");
}

#[test]
fn c3bc_compile_from_mir_accepts_value_ne() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ValueNe,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn c3bc_hooks_after_value_eq_stack() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");

    let unify = std::fs::read_to_string(root.join("crates/syx-driver/src/mir_unify.rs"))
        .expect("mir_unify.rs");
    let pred_u = unify
        .find("verify_mir_value_eq_stack_floor")
        .expect("value-eq-stack unify");
    let this_u = unify
        .find("verify_mir_value_ne_stack_floor")
        .expect("value_ne-stack unify");
    assert!(
        this_u > pred_u,
        "unify value_ne-stack floor must follow value-eq-stack floor"
    );

    let codegen = std::fs::read_to_string(root.join("crates/syx-codegen/src/lib.rs"))
        .expect("codegen");
    let start = codegen
        .find("pub fn compile_from_mir_with_source")
        .expect("compile_from_mir_with_source");
    let after = &codegen[start + 1..];
    let rel = after.find("\n    pub fn ").unwrap_or(5000);
    let body = &codegen[start..start + 1 + rel];
    let pred_c = body
        .find("verify_mir_value_eq_stack_floor_functions")
        .expect("value-eq-stack codegen");
    let this_c = body
        .find("verify_mir_value_ne_stack_floor_functions")
        .expect("value_ne-stack codegen");
    assert!(
        this_c > pred_c,
        "codegen value_ne-stack floor must follow value-eq-stack floor"
    );

    let api = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_value_ne_stack_floor.rs"))
        .expect("mir_value_ne_stack_floor.rs");
    assert!(
        api.contains("MIR055")
            && api.contains("C-3bc")
            && api.contains("Not a change to `is_suite1_pilot_mir_op`")
            && api.contains("verify_mir_value_ne_stack_floor")
            && api.contains("MirOp::ValueNe")
            && api.contains("Some((2, 1))")
    );
}
