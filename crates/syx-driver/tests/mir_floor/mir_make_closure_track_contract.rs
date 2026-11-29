//! C-3el: MakeClosure Δ=(cap,1) track-through (reuse MIR038 / MIR017; C-3d special-case ≠ MIR004).
//! Δ via immediate cap; cap=0 empty-stack OK. ≠ MIR016 name resolve. ≠ CallClosure full arity.

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_make_closure_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("make_closure_track"),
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
fn make_closure_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::MakeClosure(SmolStr::new("f"), 1)),
        "C-3el: MakeClosure must be suite1 pilot"
    );
}

#[test]
fn empty_make_closure_cap1_mir038_via_c3d() {
    // Track-through: MakeClosure(_,1) needs height≥1; empty stack → MIR038 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::MakeClosure(SmolStr::new("f"), 1), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR038 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR038"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("MakeClosure") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_make_closure_still_mir038_via_c3al() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![MirOp::MakeClosure(SmolStr::new("f"), 1), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_make_closure_stack_floor(&mir).expect_err("MIR038");
    assert_eq!(err.code.as_deref(), Some("MIR038"), "{err}");
}

#[test]
fn make_closure_cap0_empty_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![MirOp::MakeClosure(SmolStr::new("f"), 0), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("MakeClosure(_,0) empty OK");
}

#[test]
fn const_then_make_closure_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![
                MirOp::ConstI32(1),
                MirOp::MakeClosure(SmolStr::new("f"), 1),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; MakeClosure(_,1)");
}

#[test]
fn make_closure_cap0_then_array_build_mir017() {
    // Track-through: MakeClosure(_,0) → height 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3el, MakeClosure abandoned the C-3d/C-3q stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            0,
            vec![
                MirOp::MakeClosure(SmolStr::new("z"), 0),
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
fn catch_still_abandons_before_make_closure() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            0,
            vec![
                MirOp::Catch,
                MirOp::MakeClosure(SmolStr::new("f"), 1),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_make_closure_cap1() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            0,
            vec![MirOp::MakeClosure(SmolStr::new("f"), 1), MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR038 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR038"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::MakeClosure(_, _)")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3el"),
        "suite1 must list MakeClosure (C-3el)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::MakeClosure")
            && (stack.contains("MakeClosure(_, cap) => Some((*cap, 1))")
                || stack.contains("*cap, 1")),
        "C-3d stack_effect must treat MakeClosure as (cap,1)"
    );
    assert!(
        stack.contains("MIR038") && stack.contains("C-3el"),
        "C-3d must special-case MakeClosure underflow → MIR038"
    );
}
