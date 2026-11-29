//! C-3cq: Pop Δ=(1,0) track-through (reuse MIR024 / MIR062; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_opaque_value_eq_stack_floor, verify_mir_pop_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("pop_track"),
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
fn pop_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::Pop),
        "C-3cq: Pop must be suite1 pilot"
    );
}

#[test]
fn empty_pop_mir024_via_c3d() {
    // Track-through on suite1: empty Pop → MIR024 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::Pop, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR024 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR024"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("Pop") && text.contains("underflow"), "{text}");
}

#[test]
fn empty_pop_still_mir024_via_c3x() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::Pop, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_pop_stack_floor(&mir).expect_err("MIR024");
    assert_eq!(err.code.as_deref(), Some("MIR024"), "{err}");
}

#[test]
fn const_then_pop_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::Pop, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; Pop");
}

#[test]
fn pop_then_opaque_value_eq_mir062() {
    // Track-through: height 0 after Pop; OpaqueValueEq needs 2 → MIR062.
    // Before C-3cq, Pop abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::Pop,
                MirOp::OpaqueValueEq,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_opaque_value_eq_stack_floor(&mir).expect_err("MIR062 after track");
    assert_eq!(err.code.as_deref(), Some("MIR062"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("OpaqueValueEq") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn catch_still_abandons_before_pop() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::Pop, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_pop() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Pop, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR024 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR024"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::Pop")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3cq"),
        "suite1 must list Pop (C-3cq)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains(
            "MirOp::StoreLocal(_) | MirOp::StoreGlobal(_) | MirOp::Pop | MirOp::Throw | MirOp::ReturnErr => Some((1, 0))"
        ) || stack.contains(
            "MirOp::StoreLocal(_) | MirOp::StoreGlobal(_) | MirOp::Pop => Some((1, 0))"
        ),
        "C-3d stack_effect must treat Pop as (1,0)"
    );
    assert!(
        stack.contains("MIR024") && stack.contains("C-3cq"),
        "C-3d must special-case Pop underflow → MIR024"
    );
}
