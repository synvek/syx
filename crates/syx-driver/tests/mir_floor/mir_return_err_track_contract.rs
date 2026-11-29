//! C-3ed: ReturnErr Δ=(1,0) track-through (reuse MIR071 / MIR017; C-3d special-case ≠ MIR004).
//! ≠ MIR009 (full exception; C-3i orthogonal).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_return_err_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("return_err_track"),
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
fn return_err_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::ReturnErr),
        "C-3ed: ReturnErr must be suite1 pilot"
    );
}

#[test]
fn empty_return_err_mir071_via_c3d() {
    // Track-through on suite1: empty ReturnErr → MIR071 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::ReturnErr, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR071 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR071"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("ReturnErr") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_return_err_still_mir071_via_c3bs() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::ReturnErr, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_return_err_stack_floor(&mir).expect_err("MIR071");
    assert_eq!(err.code.as_deref(), Some("MIR071"), "{err}");
}

#[test]
fn const_then_return_err_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::ReturnErr, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; ReturnErr");
}

#[test]
fn return_err_then_array_build_mir017() {
    // Track-through: Const → 1; ReturnErr → 0; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3ed, ReturnErr abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::ReturnErr,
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
fn catch_still_abandons_before_return_err() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::ReturnErr, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_return_err() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::ReturnErr, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR071 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR071"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::ReturnErr")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3ed"),
        "suite1 must list ReturnErr (C-3ed)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::ReturnErr")
            && (stack.contains(
                "MirOp::StoreLocal(_) | MirOp::StoreGlobal(_) | MirOp::Pop | MirOp::Throw | MirOp::ReturnErr => Some((1, 0))"
            ) || stack.contains("MirOp::ReturnErr => Some((1, 0))")),
        "C-3d stack_effect must treat ReturnErr as (1,0)"
    );
    assert!(
        stack.contains("MIR071") && stack.contains("C-3ed"),
        "C-3d must special-case ReturnErr underflow → MIR071"
    );
}
