//! C-3ef: ActorCall Δ=(n,1) track-through (reuse MIR075 / MIR017; C-3d special-case ≠ MIR004).
//! ≠ MIR016 (named-callee; C-3p orthogonal).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_actor_call_stack_floor, verify_mir_build_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("actor_call_track"),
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
fn actor_call_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::ActorCall(SmolStr::new("f"))),
        "C-3ef: ActorCall must be suite1 pilot"
    );
}

#[test]
fn empty_actor_call_mir075_via_c3d() {
    // Track-through: known f needs 1 arg; empty stack → MIR075 (not MIR004).
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::ActorCall(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR075 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR075"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("ActorCall") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_actor_call_still_mir075_via_c3bw() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::ActorCall(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_actor_call_stack_floor(&mir).expect_err("MIR075");
    assert_eq!(err.code.as_deref(), Some("MIR075"), "{err}");
}

#[test]
fn const_then_actor_call_ok() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::ConstI32(1),
                    MirOp::ActorCall(SmolStr::new("f")),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; ActorCall(n=1)");
}

#[test]
fn actor_call_n0_then_array_build_mir017() {
    // Track-through: ActorCall(n=0) → height 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3ef, ActorCall abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![
            flat_fn("z", 0, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![
                    MirOp::ActorCall(SmolStr::new("z")),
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
fn catch_still_abandons_before_actor_call() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::Catch,
                    MirOp::ActorCall(SmolStr::new("f")),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_actor_call() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "main",
                0,
                vec![MirOp::ActorCall(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR075 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR075"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::ActorCall(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3ef"),
        "suite1 must list ActorCall (C-3ef)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::ActorCall")
            && (stack.contains("MirOp::Call(name) | MirOp::ActorCall(name)")
                || stack.contains("MirOp::Call(name) | MirOp::ActorCall(name) | MirOp::ActorSend(name)")
                || stack.contains("MirOp::ActorCall(name) =>")),
        "C-3d stack_effect must treat ActorCall as (n,1) via callees"
    );
    assert!(
        stack.contains("MIR075") && stack.contains("C-3ef"),
        "C-3d must special-case ActorCall underflow → MIR075"
    );
}
