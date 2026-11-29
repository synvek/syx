//! C-3ej: CallWitness Δ=(n,1) track-through (reuse MIR077 / MIR017; C-3d special-case ≠ MIR004).
//! Δ via method index (`functions[method].param_count`); ≠ callees name table.
//! ≠ MIR015 (fn-index OOB; C-3o orthogonal). ≠ full witness arity semantics.

use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_call_witness_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};
use smol_str::SmolStr;

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("call_witness_track"),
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
fn call_witness_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::CallWitness(0, 0)),
        "C-3ej: CallWitness must be suite1 pilot"
    );
}

#[test]
fn empty_call_witness_mir077_via_c3d() {
    // Track-through: functions[0] needs 1 arg; empty stack CallWitness(0,0) → MIR077 (not MIR004).
    // Method index 0 → first function's param_count.
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::CallWitness(0, 0), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR077 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR077"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("CallWitness") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_call_witness_still_mir077_via_c3by() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::CallWitness(0, 0), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_call_witness_stack_floor(&mir).expect_err("MIR077");
    assert_eq!(err.code.as_deref(), Some("MIR077"), "{err}");
}

#[test]
fn const_then_call_witness_ok() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::ConstI32(1),
                    MirOp::CallWitness(0, 0),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; CallWitness(n=1)");
}

#[test]
fn call_witness_n0_then_array_build_mir017() {
    // Track-through: CallWitness method with n=0 → height 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3ej, CallWitness abandoned the C-3d/C-3q stream (false green).
    let mir = MirModule {
        functions: vec![
            flat_fn("z", 0, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![
                    MirOp::CallWitness(0, 0),
                    MirOp::ArrayBuild(3),
                    MirOp::Return,
                ],
            ),
        ],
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
fn catch_still_abandons_before_call_witness() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::Catch,
                    MirOp::CallWitness(0, 0),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_call_witness() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "main",
                0,
                vec![MirOp::CallWitness(0, 0), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR077 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR077"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::CallWitness(_, _)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3ej"),
        "suite1 must list CallWitness (C-3ej)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::CallWitness")
            && stack.contains("by_index.get")
            && (stack.contains("CallWitness(_, method)") || stack.contains("CallWitness(_, m)")),
        "C-3d stack_effect must treat CallWitness as (n,1) via by_index"
    );
    assert!(
        stack.contains("MIR077") && stack.contains("C-3ej"),
        "C-3d must special-case CallWitness underflow → MIR077"
    );
}
