//! C-3eg: ActorSend Δ=(n,1) track-through (reuse MIR072 / MIR017; C-3d special-case ≠ MIR004).
//! ≠ MIR016 (named-callee; C-3p orthogonal).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_actor_send_stack_floor, verify_mir_build_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("actor_send_track"),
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
fn actor_send_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::ActorSend(SmolStr::new("f"))),
        "C-3eg: ActorSend must be suite1 pilot"
    );
}

#[test]
fn empty_actor_send_mir072_via_c3d() {
    // Track-through: known f needs 1 arg; empty stack → MIR072 (not MIR004).
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::ActorSend(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR072 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR072"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("ActorSend") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_actor_send_still_mir072_via_c3bt() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::ActorSend(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_actor_send_stack_floor(&mir).expect_err("MIR072");
    assert_eq!(err.code.as_deref(), Some("MIR072"), "{err}");
}

#[test]
fn const_then_actor_send_ok() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::ConstI32(1),
                    MirOp::ActorSend(SmolStr::new("f")),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; ActorSend(n=1)");
}

#[test]
fn actor_send_n0_then_array_build_mir017() {
    // Track-through: ActorSend(n=0) → height 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3eg, ActorSend abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![
            flat_fn("z", 0, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![
                    MirOp::ActorSend(SmolStr::new("z")),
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
fn catch_still_abandons_before_actor_send() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::Catch,
                    MirOp::ActorSend(SmolStr::new("f")),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_actor_send() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "main",
                0,
                vec![MirOp::ActorSend(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR072 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR072"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::ActorSend(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3eg"),
        "suite1 must list ActorSend (C-3eg)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::ActorSend")
            && (stack.contains(
                "MirOp::Call(name) | MirOp::ActorCall(name) | MirOp::ActorSend(name)"
            ) || stack.contains("| MirOp::ActorSend(name)")
                || stack.contains("MirOp::ActorSend(name) =>")),
        "C-3d stack_effect must treat ActorSend as (n,1) via callees"
    );
    assert!(
        stack.contains("MIR072") && stack.contains("C-3eg"),
        "C-3d must special-case ActorSend underflow → MIR072"
    );
}
