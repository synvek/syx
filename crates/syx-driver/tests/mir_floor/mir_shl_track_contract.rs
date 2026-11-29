//! C-3dr: Shl Δ=(2,1) track-through (reuse MIR042 / MIR017; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_shl_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("shl_track"),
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
fn shl_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::Shl { kind: 0 }),
        "C-3dr: Shl must be suite1 pilot"
    );
}

#[test]
fn empty_shl_mir042_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::Shl { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR042 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR042"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("Shl") && text.contains("underflow"), "{text}");
}

#[test]
fn single_value_shl_mir042_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::Shl { kind: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR042 single");
    assert_eq!(err.code.as_deref(), Some("MIR042"), "{err}");
}

#[test]
fn empty_shl_still_mir042_via_c3ap() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::Shl { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_shl_stack_floor(&mir).expect_err("MIR042");
    assert_eq!(err.code.as_deref(), Some("MIR042"), "{err}");
}

#[test]
fn const_pair_then_shl_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::Shl { kind: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Const×2; Shl");
}

#[test]
fn shl_then_array_build_mir017() {
    // Track-through: Const×2 → 2; Shl → 1; ArrayBuild(3) needs 3 → MIR017.
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::Shl { kind: 0 },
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
fn catch_still_abandons_before_shl() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::Catch,
                MirOp::Shl { kind: 0 },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_shl() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![MirOp::Shl { kind: 0 }, MirOp::Return],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR042 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR042"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::Shl { .. }")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3dr"),
        "suite1 must list Shl (C-3dr)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::Shl { .. }")
            && (stack.contains(
                "Add { .. } | MirOp::Sub { .. } | MirOp::Mul { .. } | MirOp::Div { .. } | MirOp::Mod { .. } | MirOp::Eq | MirOp::Ne | MirOp::Lt { .. } | MirOp::Le { .. } | MirOp::Gt { .. } | MirOp::Ge { .. } | MirOp::And | MirOp::Or | MirOp::ConcatStr | MirOp::ValueEq | MirOp::ValueNe | MirOp::RefEq | MirOp::RefNe | MirOp::ArrayGet | MirOp::ObjectGet | MirOp::OpaqueValueEq | MirOp::BitAnd { .. } | MirOp::BitOr { .. } | MirOp::BitXor { .. } | MirOp::Shl { .. } | MirOp::Shr { .. }"
            ) || stack.contains("MirOp::Shl { .. } => Some((2, 1))")),
        "C-3d stack_effect must treat Shl as (2,1)"
    );
    assert!(
        stack.contains("MIR042") && stack.contains("C-3dr"),
        "C-3d must special-case Shl underflow → MIR042"
    );
}
