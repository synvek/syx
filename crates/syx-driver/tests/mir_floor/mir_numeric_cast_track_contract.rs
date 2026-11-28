//! C-3cw: NumericCast Δ=(1,1) track-through (reuse MIR037 / MIR017; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_numeric_cast_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("numeric_cast_track"),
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
fn numeric_cast_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::NumericCast { from: 0, to: 0 }),
        "C-3cw: NumericCast must be suite1 pilot"
    );
}

#[test]
fn empty_numeric_cast_mir037_via_c3d() {
    // Track-through on suite1: empty NumericCast → MIR037 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::NumericCast { from: 0, to: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR037 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR037"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("NumericCast") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_numeric_cast_still_mir037_via_c3ak() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::NumericCast { from: 0, to: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_numeric_cast_stack_floor(&mir).expect_err("MIR037");
    assert_eq!(err.code.as_deref(), Some("MIR037"), "{err}");
}

#[test]
fn const_then_numeric_cast_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::NumericCast { from: 0, to: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; NumericCast");
}

#[test]
fn numeric_cast_then_array_build_mir017() {
    // Track-through: Const → 1; NumericCast → 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3cw, NumericCast abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::NumericCast { from: 0, to: 0 },
                MirOp::ArrayBuild(3),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_build_stack_floor(&mir).expect_err("MIR017 after track");
    assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("ArrayBuild") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn catch_still_abandons_before_numeric_cast() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::Catch,
                MirOp::NumericCast { from: 0, to: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_numeric_cast() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::NumericCast { from: 0, to: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR037 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR037"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::NumericCast")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3cw"),
        "suite1 must list NumericCast (C-3cw)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::NumericCast { .. }")
            && (stack.contains(
                "Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot { .. } | MirOp::NumericCast"
            ) || stack.contains("MirOp::NumericCast { .. } => Some((1, 1))")),
        "C-3d stack_effect must treat NumericCast as (1,1)"
    );
    assert!(
        stack.contains("MIR037") && stack.contains("C-3cw"),
        "C-3d must special-case NumericCast underflow → MIR037"
    );
}
