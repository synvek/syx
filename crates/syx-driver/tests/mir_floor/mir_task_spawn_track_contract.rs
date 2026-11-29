//! C-3eh: TaskSpawn Δ=(n,1) track-through (reuse MIR073 / MIR017; C-3d special-case ≠ MIR004).
//! ≠ MIR016 (named-callee; C-3p orthogonal).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_stack_floor,
    verify_mir_task_spawn_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("task_spawn_track"),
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
fn task_spawn_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::TaskSpawn(SmolStr::new("f"))),
        "C-3eh: TaskSpawn must be suite1 pilot"
    );
}

#[test]
fn empty_task_spawn_mir073_via_c3d() {
    // Track-through: known f needs 1 arg; empty stack → MIR073 (not MIR004).
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::TaskSpawn(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR073 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR073"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("TaskSpawn") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_task_spawn_still_mir073_via_c3bu() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![MirOp::TaskSpawn(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let err = verify_mir_task_spawn_stack_floor(&mir).expect_err("MIR073");
    assert_eq!(err.code.as_deref(), Some("MIR073"), "{err}");
}

#[test]
fn const_then_task_spawn_ok() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::ConstI32(1),
                    MirOp::TaskSpawn(SmolStr::new("f")),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; TaskSpawn(n=1)");
}

#[test]
fn task_spawn_n0_then_array_build_mir017() {
    // Track-through: TaskSpawn(n=0) → height 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3eh, TaskSpawn abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![
            flat_fn("z", 0, vec![MirOp::Return]),
            flat_fn(
                "bad",
                0,
                vec![
                    MirOp::TaskSpawn(SmolStr::new("z")),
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
fn catch_still_abandons_before_task_spawn() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "ok",
                0,
                vec![
                    MirOp::Catch,
                    MirOp::TaskSpawn(SmolStr::new("f")),
                    MirOp::Return,
                ],
            ),
        ],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_task_spawn() {
    let mir = MirModule {
        functions: vec![
            flat_fn("f", 1, vec![MirOp::Return]),
            flat_fn(
                "main",
                0,
                vec![MirOp::TaskSpawn(SmolStr::new("f")), MirOp::Return],
            ),
        ],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR073 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR073"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::TaskSpawn(_)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3eh"),
        "suite1 must list TaskSpawn (C-3eh)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::TaskSpawn")
            && (stack.contains("| MirOp::TaskSpawn(name)")
                || stack.contains("MirOp::TaskSpawn(name) =>")),
        "C-3d stack_effect must treat TaskSpawn as (n,1) via callees"
    );
    assert!(
        stack.contains("MIR073") && stack.contains("C-3eh"),
        "C-3d must special-case TaskSpawn underflow → MIR073"
    );
}
