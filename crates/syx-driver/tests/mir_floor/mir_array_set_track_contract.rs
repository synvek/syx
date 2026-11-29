//! C-3dt: ArraySet Δ=(3,1) track-through (reuse MIR060 / MIR017; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_array_set_stack_floor, verify_mir_build_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("array_set_track"),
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
fn array_set_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::ArraySet),
        "C-3dt: ArraySet must be suite1 pilot"
    );
}

#[test]
fn empty_array_set_mir060_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::ArraySet, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR060 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR060"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("ArraySet") && text.contains("underflow"), "{text}");
}

#[test]
fn two_value_array_set_mir060_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ArraySet,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR060 height=2");
    assert_eq!(err.code.as_deref(), Some("MIR060"), "{err}");
}

#[test]
fn empty_array_set_still_mir060_via_c3bh() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::ArraySet, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_array_set_stack_floor(&mir).expect_err("MIR060");
    assert_eq!(err.code.as_deref(), Some("MIR060"), "{err}");
}

#[test]
fn const_triple_then_array_set_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::ArraySet,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Const×3; ArraySet");
}

#[test]
fn array_set_then_array_build_mir017() {
    // Track-through: Const×3 → 3; ArraySet → 1; ArrayBuild(3) needs 3 → MIR017.
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::ArraySet,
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
fn catch_still_abandons_before_array_set() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::Catch,
                MirOp::ArraySet,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_array_set() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::ArraySet, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR060 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR060"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::ArraySet")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3dt"),
        "suite1 must list ArraySet (C-3dt)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::ArraySet => Some((3, 1))")
            || stack.contains("MirOp::ArraySet | MirOp::ObjectSet => Some((3, 1))"),
        "C-3d stack_effect must treat ArraySet as (3,1) independent arm"
    );
    assert!(
        !stack.contains("| MirOp::ArraySet =>")
            || !stack
                .lines()
                .any(|l| l.contains("MirOp::Add { .. }") && l.contains("ArraySet") && l.contains("=>")),
        "ArraySet must not be merged into the (2,1) arm"
    );
    assert!(
        stack.contains("MIR060") && stack.contains("C-3dt"),
        "C-3d must special-case ArraySet underflow → MIR060"
    );
}
