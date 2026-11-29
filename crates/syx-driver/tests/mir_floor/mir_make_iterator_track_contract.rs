//! C-3dw: MakeIterator Δ=(1,1) track-through (reuse MIR067 / MIR017; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_make_iterator_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("make_iterator_track"),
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
fn make_iterator_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::MakeIterator),
        "C-3dw: MakeIterator must be suite1 pilot"
    );
}

#[test]
fn empty_make_iterator_mir067_via_c3d() {
    // Track-through on suite1: empty MakeIterator → MIR067 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::MakeIterator, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR067 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR067"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("MakeIterator") && text.contains("underflow"), "{text}");
}

#[test]
fn empty_make_iterator_still_mir067_via_c3bo() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::MakeIterator, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_make_iterator_stack_floor(&mir).expect_err("MIR067");
    assert_eq!(err.code.as_deref(), Some("MIR067"), "{err}");
}

#[test]
fn const_then_make_iterator_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::MakeIterator, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; MakeIterator");
}

#[test]
fn make_iterator_then_array_build_mir017() {
    // Track-through: Const → 1; MakeIterator → 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3dw, MakeIterator abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::MakeIterator,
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
fn catch_still_abandons_before_make_iterator() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::MakeIterator, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_make_iterator() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::MakeIterator, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR067 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR067"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::MakeIterator")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3dw"),
        "suite1 must list MakeIterator (C-3dw)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::MakeIterator")
            && (stack.contains(
                "Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot { .. } | MirOp::NumericCast { .. } | MirOp::ArrSorted | MirOp::MakeIterator"
            ) || stack.contains("MirOp::MakeIterator => Some((1, 1))")),
        "C-3d stack_effect must treat MakeIterator as (1,1)"
    );
    assert!(
        stack.contains("MIR067") && stack.contains("C-3dw"),
        "C-3d must special-case MakeIterator underflow → MIR067"
    );
}
