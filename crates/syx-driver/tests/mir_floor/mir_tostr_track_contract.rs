//! C-3cs: ToStr Δ=(1,1) track-through (reuse MIR033 / MIR017; C-3d special-case ≠ MIR004).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_stack_floor,
    verify_mir_tostr_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("tostr_track"),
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
fn tostr_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::ToStr),
        "C-3cs: ToStr must be suite1 pilot"
    );
}

#[test]
fn empty_tostr_mir033_via_c3d() {
    // Track-through on suite1: empty ToStr → MIR033 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::ToStr, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR033 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR033"), "{err}");
    let text = format!("{err}");
    assert!(text.contains("ToStr") && text.contains("underflow"), "{text}");
}

#[test]
fn empty_tostr_still_mir033_via_c3ag() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::ToStr, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_tostr_stack_floor(&mir).expect_err("MIR033");
    assert_eq!(err.code.as_deref(), Some("MIR033"), "{err}");
}

#[test]
fn const_then_tostr_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::ToStr, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; ToStr");
}

#[test]
fn tostr_then_array_build_mir017() {
    // Track-through: Const → 1; ToStr → 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3cs, ToStr abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::ToStr,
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
fn catch_still_abandons_before_tostr() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::ToStr, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_tostr() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::ToStr, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR033 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR033"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::ToStr")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3cs"),
        "suite1 must list ToStr (C-3cs)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::ToStr")
            && (stack.contains("Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot { .. } | MirOp::NumericCast")
                || stack.contains("Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot")
                || stack.contains("MirOp::Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } => Some((1, 1))")
                || stack.contains("MirOp::Print | MirOp::ToStr | MirOp::Not => Some((1, 1))")
                || stack.contains("MirOp::Print | MirOp::ToStr => Some((1, 1))")
                || stack.contains("MirOp::ToStr => Some((1, 1))")),
        "C-3d stack_effect must treat ToStr as (1,1)"
    );
    assert!(
        stack.contains("MIR033") && stack.contains("C-3cs"),
        "C-3d must special-case ToStr underflow → MIR033"
    );
}
