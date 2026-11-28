//! C-3ck: AwaitPoll Δ=(0,0) track-through (reuse MIR004 / MIR076; no fake AwaitPoll underflow).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_iterator_next_stack_floor, verify_mir_stack_floor,
    MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("await_poll_track"),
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
fn await_poll_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::AwaitPoll),
        "C-3ck: AwaitPoll must be suite1 pilot"
    );
}

#[test]
fn await_poll_then_store_local_mir004() {
    // Track-through: height stays 0 across AwaitPoll; StoreLocal underflows → MIR004.
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::AwaitPoll, MirOp::StoreLocal(0), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR004 after track");
    assert_eq!(err.code.as_deref(), Some("MIR004"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("StoreLocal") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn await_poll_after_const_then_store_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::AwaitPoll,
                MirOp::StoreLocal(0),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("height preserved across AwaitPoll");
}

#[test]
fn await_poll_then_iterator_next_mir076() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::AwaitPoll, MirOp::IteratorNext, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_iterator_next_stack_floor(&mir).expect_err("MIR076");
    assert_eq!(err.code.as_deref(), Some("MIR076"), "{err}");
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
fn compile_from_mir_rejects_store_after_await_poll() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::AwaitPoll, MirOp::StoreLocal(0), MirOp::Return],
        )],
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
        types.contains("MirOp::AwaitPoll")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3ck"),
        "suite1 must list AwaitPoll (C-3ck)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::Jump(_) | MirOp::AwaitPoll => Some((0, 0))"),
        "C-3d stack_effect must treat AwaitPoll as (0,0)"
    );
}
