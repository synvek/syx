//! C-3em: Array/Dict/SetBuild Δ track-through (reuse MIR017; C-3d special-case ≠ MIR004).
//! Δ via immediates: Array/Set (n,1); Dict (2n,1). ArrayBuild(0) empty-stack OK.

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_stack_floor, MirFunction,
    MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("build_track"),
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

fn flat_fn(name: &str, param_count: u32, ops: Vec<MirOp>) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count,
        local_count: param_count,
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
fn build_ops_are_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::ArrayBuild(3))
            && is_suite1_pilot_mir_op(&MirOp::DictBuild(1))
            && is_suite1_pilot_mir_op(&MirOp::SetBuild(2)),
        "C-3em: Array/Dict/SetBuild must be suite1 pilot"
    );
}

#[test]
fn empty_array_build_mir017_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::ArrayBuild(3), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR017 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("ArrayBuild") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_array_build_still_mir017_via_c3q() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::ArrayBuild(3), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_build_stack_floor(&mir).expect_err("MIR017");
    assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
}

#[test]
fn empty_dict_build_mir017_via_c3d() {
    // DictBuild(1) needs 2 values.
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::DictBuild(1), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR017 DictBuild");
    assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
}

#[test]
fn empty_set_build_mir017_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::SetBuild(2), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR017 SetBuild");
    assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
}

#[test]
fn array_build_zero_empty_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![MirOp::ArrayBuild(0), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ArrayBuild(0) empty OK");
}

#[test]
fn const_then_array_build_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ArrayBuild(2),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Const×2; ArrayBuild(2)");
}

#[test]
fn array_build_zero_then_array_build3_mir017() {
    // Track-through: ArrayBuild(0) → height 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3em, Build abandoned the C-3d stream (false green on C-3d).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![
                MirOp::ArrayBuild(0),
                MirOp::ArrayBuild(3),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR017 after track");
    assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("ArrayBuild") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn catch_still_abandons_before_array_build() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![
                MirOp::Catch,
                MirOp::ArrayBuild(3),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_array_build() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            0,
            vec![MirOp::ArrayBuild(3), MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR017 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR017"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::ArrayBuild(_)")
            && types.contains("MirOp::DictBuild(_)")
            && types.contains("MirOp::SetBuild(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3em"),
        "suite1 must list Array/Dict/SetBuild (C-3em)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::ArrayBuild")
            && stack.contains("MirOp::DictBuild")
            && stack.contains("saturating_mul(2)"),
        "C-3d stack_effect must treat Build ops with C-3q deltas"
    );
    assert!(
        stack.contains("MIR017") && stack.contains("C-3em"),
        "C-3d must special-case Build underflow → MIR017"
    );
}
