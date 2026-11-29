//! C-3cp: StoreGlobal Δ=(1,0) track-through (reuse MIR063 / MIR062; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_opaque_value_eq_stack_floor, verify_mir_stack_floor,
    verify_mir_store_global_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("store_global_track"),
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
fn store_global_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::StoreGlobal(0)),
        "C-3cp: StoreGlobal must be suite1 pilot"
    );
}

#[test]
fn empty_store_global_mir063_via_c3d() {
    // Track-through on suite1: empty StoreGlobal → MIR063 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::StoreGlobal(0), MirOp::Return],
        )],
        global_count: 1,
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR063 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR063"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("StoreGlobal") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_store_global_still_mir063_via_c3bk() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::StoreGlobal(0), MirOp::Return],
        )],
        global_count: 1,
        ..Default::default()
    };
    let err = verify_mir_store_global_stack_floor(&mir).expect_err("MIR063");
    assert_eq!(err.code.as_deref(), Some("MIR063"), "{err}");
}

#[test]
fn const_then_store_global_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::StoreGlobal(0), MirOp::Return],
        )],
        global_count: 1,
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; StoreGlobal");
}

#[test]
fn load_global_then_store_global_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::LoadGlobal(0), MirOp::StoreGlobal(0), MirOp::Return],
        )],
        global_count: 1,
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("LoadGlobal; StoreGlobal");
}

#[test]
fn store_global_then_opaque_value_eq_mir062() {
    // Track-through: height 0 after StoreGlobal; OpaqueValueEq needs 2 → MIR062.
    // Before C-3cp, StoreGlobal abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::StoreGlobal(0),
                MirOp::OpaqueValueEq,
                MirOp::Return,
            ],
        )],
        global_count: 1,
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
fn catch_still_abandons_before_store() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::StoreGlobal(0), MirOp::Return],
        )],
        global_count: 1,
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_store_global() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::StoreGlobal(0), MirOp::Return],
        )],
        global_count: 1,
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR063 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR063"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::StoreGlobal(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3cp"),
        "suite1 must list StoreGlobal (C-3cp)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        (stack.contains(
            "MirOp::StoreLocal(_) | MirOp::StoreGlobal(_) | MirOp::Pop | MirOp::Throw | MirOp::ReturnErr => Some((1, 0))"
        ) || stack.contains(
            "MirOp::StoreLocal(_) | MirOp::StoreGlobal(_) | MirOp::Pop => Some((1, 0))"
        ))
            || stack.contains("MirOp::StoreLocal(_) | MirOp::StoreGlobal(_) => Some((1, 0))"),
        "C-3d stack_effect must treat StoreGlobal as (1,0)"
    );
    assert!(
        stack.contains("MIR063") && stack.contains("C-3cp"),
        "C-3d must special-case StoreGlobal underflow → MIR063"
    );
}
