//! C-3av: MIR Le stack-height floor fail-closed (MIR048).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_le_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("c3av"),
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
fn c3av_rejects_le_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::Le { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_le_stack_floor(&mir).expect_err("underflow");
    assert_eq!(err.code.as_deref(), Some("MIR048"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("before Le") && text.contains("C-3av") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn c3av_rejects_le_single_value() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::ConstI32(1), MirOp::Le { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_le_stack_floor(&mir).expect_err("single");
    assert_eq!(err.code.as_deref(), Some("MIR048"), "{err}");
}

#[test]
fn c3av_le_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::Le { kind: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_le_stack_floor(&mir).expect("ok");
}

#[test]
fn c3av_no_le_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Return])],
        ..Default::default()
    };
    verify_mir_le_stack_floor(&mir).expect("no Le");
}

#[test]
fn c3av_empty_ok() {
    verify_mir_le_stack_floor(&MirModule::default()).expect("empty");
}

#[test]
fn c3av_abandon_non_trackable() {
    // C-3dc: Gt is suite1 track-through; Catch remains abandon sentinel.
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::Catch,
                MirOp::Le { kind: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_le_stack_floor(&mir).expect("abandon");
}

#[test]
fn c3av_abandon_store_local_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::StoreLocal(0),
                MirOp::Le { kind: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_le_stack_floor(&mir).expect("StoreLocal abandon");
}

#[test]
fn c3av_compile_from_mir_rejects_le_underflow() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::Le { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("underflow via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR048"), "{err}");
}

#[test]
fn c3av_compile_from_mir_accepts_le() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::Le { kind: 0 },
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
fn c3av_hooks_after_lt_stack() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");

    let unify = std::fs::read_to_string(root.join("crates/syx-driver/src/mir_unify.rs"))
        .expect("mir_unify.rs");
    let lt_u = unify
        .find("verify_mir_lt_stack_floor")
        .expect("lt-stack unify");
    let le_u = unify
        .find("verify_mir_le_stack_floor")
        .expect("le-stack unify");
    assert!(
        le_u > lt_u,
        "unify le-stack floor must follow lt-stack floor"
    );

    let codegen = std::fs::read_to_string(root.join("crates/syx-codegen/src/lib.rs"))
        .expect("codegen");
    let start = codegen
        .find("pub fn compile_from_mir_with_source")
        .expect("compile_from_mir_with_source");
    let after = &codegen[start + 1..];
    let rel = after.find("\n    pub fn ").unwrap_or(5000);
    let body = &codegen[start..start + 1 + rel];
    let lt_c = body
        .find("verify_mir_lt_stack_floor_functions")
        .expect("lt-stack codegen");
    let le_c = body
        .find("verify_mir_le_stack_floor_functions")
        .expect("le-stack codegen");
    assert!(
        le_c > lt_c,
        "codegen le-stack floor must follow lt-stack floor"
    );

    let api = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_le_stack_floor.rs"))
        .expect("mir_le_stack_floor.rs");
    assert!(
        api.contains("MIR048")
            && api.contains("C-3av")
            && api.contains("Not a change to `is_suite1_pilot_mir_op`")
            && api.contains("verify_mir_le_stack_floor")
            && api.contains("MirOp::Le")
            && api.contains("Some((2, 1))")
    );
}
