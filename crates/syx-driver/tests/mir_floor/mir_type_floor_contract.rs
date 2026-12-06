//! MIR pilot type-tag floor fail-closed (MIR005).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{verify_mir_type_floor, MirFunction, MirInstr, MirModule, MirOp};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("type_floor"),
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

fn flat_fn(name: &str, ops: Vec<MirOp>) -> MirFunction {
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
fn rejects_nil_add() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad_nil",
            vec![
                MirOp::ConstNil,
                MirOp::ConstI32(1),
                MirOp::Add { kind: 2 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_type_floor(&mir).expect_err("Nil Add");
    assert_eq!(err.code.as_deref(), Some("MIR005"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("type tag") && text.contains("Add"));
}

#[test]
fn rejects_str_sub() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad_sub",
            vec![
                MirOp::ConstStr("a".into()),
                MirOp::ConstI32(1),
                MirOp::Sub { kind: 2 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_type_floor(&mir).expect_err("Str Sub");
    assert_eq!(err.code.as_deref(), Some("MIR005"), "{err}");
    assert!(format!("{err}").contains("Sub"));
}

#[test]
fn rejects_bool_mul() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad_mul",
            vec![
                MirOp::ConstBool(true),
                MirOp::ConstI32(1),
                MirOp::Mul { kind: 2 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_type_floor(&mir).expect_err("Bool Mul");
    assert_eq!(err.code.as_deref(), Some("MIR005"), "{err}");
    assert!(format!("{err}").contains("Mul"));
}

#[test]
fn accepts_i32_add() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::Add { kind: 2 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_type_floor(&mir).expect("I32 Add");
}

#[test]
fn accepts_str_concat_add() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "cat",
            vec![
                MirOp::ConstStr("a".into()),
                MirOp::ConstStr("b".into()),
                MirOp::Add { kind: 2 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_type_floor(&mir).expect("Str concat Add");
}

#[test]
fn accepts_unknown_loadlocal_add() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "unk",
            vec![
                MirOp::LoadLocal(0),
                MirOp::ConstI32(1),
                MirOp::Add { kind: 2 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_type_floor(&mir).expect("Unknown Add");
}

#[test]
fn compile_from_mir_rejects_nil_add() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![
                MirOp::ConstNil,
                MirOp::ConstI32(1),
                MirOp::Add { kind: 2 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("Nil Add must MIR005 via compile_from_mir");
    assert_eq!(err.code.as_deref(), Some("MIR005"), "{err}");
}

#[test]
fn hooks_and_symbols_exist() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(
        facade.contains("verify_mir_type_tag_floor"),
        "verify_mir must sequence verify_mir_type_tag_floor"
    );
}
