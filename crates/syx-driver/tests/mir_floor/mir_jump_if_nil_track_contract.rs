//! C-3ee: JumpIfNil Δ=(1,0) track-through (reuse MIR074 / MIR017; C-3d special-case ≠ MIR004).
//! ≠ MIR007 (tag / path-sensitive; C-3g orthogonal).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_jump_if_nil_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("jump_if_nil_track"),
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
fn jump_if_nil_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::JumpIfNil(0)),
        "C-3ee: JumpIfNil must be suite1 pilot"
    );
}

#[test]
fn empty_jump_if_nil_mir074_via_c3d() {
    // Track-through on suite1: empty JumpIfNil → MIR074 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::JumpIfNil(0), MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR074 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR074"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("JumpIfNil") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_jump_if_nil_still_mir074_via_c3bv() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::JumpIfNil(0), MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_jump_if_nil_stack_floor(&mir).expect_err("MIR074");
    assert_eq!(err.code.as_deref(), Some("MIR074"), "{err}");
}

#[test]
fn const_then_jump_if_nil_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::JumpIfNil(0), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; JumpIfNil");
}

#[test]
fn jump_if_nil_then_array_build_mir017() {
    // Track-through: Const → 1; JumpIfNil → 0; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3ee, JumpIfNil abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::JumpIfNil(0),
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
fn catch_still_abandons_before_jump_if_nil() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::JumpIfNil(0), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_jump_if_nil() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::JumpIfNil(0), MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR074 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR074"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::JumpIfNil(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3ee"),
        "suite1 must list JumpIfNil (C-3ee)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::JumpIfNil")
            && (stack.contains(
                "MirOp::JumpIfFalse(_) | MirOp::JumpIfNil(_) => Some((1, 0))"
            ) || stack.contains("MirOp::JumpIfNil(_) => Some((1, 0))")),
        "C-3d stack_effect must treat JumpIfNil as (1,0)"
    );
    assert!(
        stack.contains("MIR074") && stack.contains("C-3ee"),
        "C-3d must special-case JumpIfNil underflow → MIR074"
    );
}
