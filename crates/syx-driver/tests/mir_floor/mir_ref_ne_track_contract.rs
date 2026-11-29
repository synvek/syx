//! C-3dk: RefNe Δ=(2,1) track-through (reuse MIR057 / MIR017; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_stack_floor,
    verify_mir_ref_ne_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("ref_ne_track"),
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
fn ref_ne_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::RefNe),
        "C-3dk: RefNe must be suite1 pilot"
    );
}

#[test]
fn empty_ref_ne_mir057_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::RefNe, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR057 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR057"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("RefNe") && text.contains("underflow"), "{text}");
}

#[test]
fn single_value_ref_ne_mir057_via_c3d() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::ConstI32(1), MirOp::RefNe, MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR057 single");
    assert_eq!(err.code.as_deref(), Some("MIR057"), "{err}");
}

#[test]
fn empty_ref_ne_still_mir057_via_c3be() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::RefNe, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_ref_ne_stack_floor(&mir).expect_err("MIR057");
    assert_eq!(err.code.as_deref(), Some("MIR057"), "{err}");
}

#[test]
fn const_pair_then_ref_ne_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::RefNe,
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Const×2; RefNe");
}

#[test]
fn ref_ne_then_array_build_mir017() {
    // Track-through: Const×2 → 2; RefNe → 1; ArrayBuild(3) needs 3 → MIR017.
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::RefNe,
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
fn catch_still_abandons_before_ref_ne() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::RefNe, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_ref_ne() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::RefNe, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR057 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR057"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::RefNe")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3dk"),
        "suite1 must list RefNe (C-3dk)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::RefNe")
            && (stack.contains(
                "Add { .. } | MirOp::Sub { .. } | MirOp::Mul { .. } | MirOp::Div { .. } | MirOp::Mod { .. } | MirOp::Eq | MirOp::Ne | MirOp::Lt { .. } | MirOp::Le { .. } | MirOp::Gt { .. } | MirOp::Ge { .. } | MirOp::And | MirOp::Or | MirOp::ConcatStr | MirOp::ValueEq | MirOp::ValueNe | MirOp::RefEq | MirOp::RefNe | MirOp::ArrayGet | MirOp::ObjectGet | MirOp::OpaqueValueEq | MirOp::BitAnd { .. } | MirOp::BitOr { .. } | MirOp::BitXor { .. } | MirOp::Shl { .. } | MirOp::Shr { .. }"
            ) || stack.contains("MirOp::RefNe => Some((2, 1))")),
        "C-3d stack_effect must treat RefNe as (2,1)"
    );
    assert!(
        stack.contains("MIR057") && stack.contains("C-3dk"),
        "C-3d must special-case RefNe underflow → MIR057"
    );
}
