//! C-3ek: CallIndirect Δ=(n+1,1) track-through (reuse MIR065 / MIR017; C-3d special-case ≠ MIR004).
//! Δ via immediate n (fn-idx + n args); ≠ by_index / callees name table.
//! ≠ full CallIndirect arity / ObjectGet→fn production path.

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_call_indirect_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("call_indirect_track"),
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
fn call_indirect_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::CallIndirect(0)),
        "C-3ek: CallIndirect must be suite1 pilot"
    );
}

#[test]
fn empty_call_indirect_mir065_via_c3d() {
    // Track-through: CallIndirect(0) needs height≥1; empty stack → MIR065 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::CallIndirect(0), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR065 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR065"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("CallIndirect") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_call_indirect_still_mir065_via_c3bm() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::CallIndirect(0), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_indirect_stack_floor(&mir).expect_err("MIR065");
    assert_eq!(err.code.as_deref(), Some("MIR065"), "{err}");
}

#[test]
fn const_then_call_indirect_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![
                MirOp::ConstI32(1),
                MirOp::CallIndirect(0),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; CallIndirect(0)");
}

#[test]
fn call_indirect_then_array_build_mir017() {
    // Track-through: CallIndirect(0) with 1 value → height 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3ek, CallIndirect abandoned the C-3d/C-3q stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![
                MirOp::ConstI32(0),
                MirOp::CallIndirect(0),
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
fn catch_still_abandons_before_call_indirect() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![
                MirOp::Catch,
                MirOp::CallIndirect(0),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_call_indirect() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            0,
            vec![MirOp::CallIndirect(0), MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR065 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR065"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::CallIndirect(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3ek"),
        "suite1 must list CallIndirect (C-3ek)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::CallIndirect")
            && (stack.contains("CallIndirect(n) => Some((*n + 1, 1))")
                || stack.contains("*n + 1")),
        "C-3d stack_effect must treat CallIndirect as (n+1,1)"
    );
    assert!(
        stack.contains("MIR065") && stack.contains("C-3ek"),
        "C-3d must special-case CallIndirect underflow → MIR065"
    );
}
