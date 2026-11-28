//! C-3cv: BitNot Δ=(1,1) track-through (reuse MIR036 / MIR017; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_bitnot_stack_floor, verify_mir_build_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("bitnot_track"),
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
fn bitnot_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::BitNot { kind: 0 }),
        "C-3cv: BitNot must be suite1 pilot"
    );
}

#[test]
fn empty_bitnot_mir036_via_c3d() {
    // Track-through on suite1: empty BitNot → MIR036 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::BitNot { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR036 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR036"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("BitNot") && text.contains("underflow"), "{text}");
}

#[test]
fn empty_bitnot_still_mir036_via_c3aj() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::BitNot { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_bitnot_stack_floor(&mir).expect_err("MIR036");
    assert_eq!(err.code.as_deref(), Some("MIR036"), "{err}");
}

#[test]
fn const_then_bitnot_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::BitNot { kind: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; BitNot");
}

#[test]
fn bitnot_then_array_build_mir017() {
    // Track-through: Const → 1; BitNot → 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3cv, BitNot abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::BitNot { kind: 0 },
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
fn catch_still_abandons_before_bitnot() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::BitNot { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_bitnot() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::BitNot { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR036 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR036"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::BitNot")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3cv"),
        "suite1 must list BitNot (C-3cv)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::BitNot { .. }")
            && (stack.contains("Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot { .. } | MirOp::NumericCast")
                || stack.contains("Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot")
                || stack.contains("MirOp::BitNot { .. } => Some((1, 1))")),
        "C-3d stack_effect must treat BitNot as (1,1)"
    );
    assert!(
        stack.contains("MIR036") && stack.contains("C-3cv"),
        "C-3d must special-case BitNot underflow → MIR036"
    );
}
