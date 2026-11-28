//! C-3co: LoadGlobal Δ=(0,1) track-through (reuse MIR004 / MIR063; no fake LoadGlobal underflow).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_stack_floor, verify_mir_store_global_stack_floor,
    MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("load_global_track"),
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
fn load_global_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::LoadGlobal(0)),
        "C-3co: LoadGlobal must be suite1 pilot"
    );
}

#[test]
fn load_global_then_add_mir004() {
    // Track-through: height becomes 1 after LoadGlobal; Add needs 2 → MIR004.
    // Before C-3co, LoadGlobal abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::LoadGlobal(0),
                MirOp::Add { kind: 0 },
                MirOp::Return,
            ],
        )],
        global_count: 1,
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR004 after track");
    assert_eq!(err.code.as_deref(), Some("MIR004"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("Add") && text.contains("underflow"), "{text}");
}

#[test]
fn load_global_then_store_local_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::LoadGlobal(0), MirOp::StoreLocal(0), MirOp::Return],
        )],
        global_count: 1,
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("LoadGlobal pushes then StoreLocal");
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
    verify_mir_store_global_stack_floor(&mir).expect("track through LoadGlobal then StoreGlobal");
}

#[test]
fn empty_store_global_still_mir063() {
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
fn catch_still_abandons_before_store() {
    // Non-trackable sentinel remains abandon (no false MIR004).
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::StoreLocal(0), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_add_after_load_global() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![
                MirOp::LoadGlobal(0),
                MirOp::Add { kind: 0 },
                MirOp::Return,
            ],
        )],
        global_count: 1,
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR004 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR004"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::LoadGlobal(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3co"),
        "suite1 must list LoadGlobal (C-3co)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::LoadLocal(_) | MirOp::LoadGlobal(_) => Some((0, 1))"),
        "C-3d stack_effect must treat LoadGlobal as (0,1)"
    );
}
