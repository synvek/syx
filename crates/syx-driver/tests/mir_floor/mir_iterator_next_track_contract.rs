//! C-3ea: IteratorNext Δ=(1,1) track-through (reuse MIR076 / MIR017; C-3d special-case ≠ MIR004).
//! Nominal (1,1); ≠ VM success +3 / exhausted +1.

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    is_suite1_pilot_mir_op, verify_mir_build_stack_floor, verify_mir_iterator_next_stack_floor,
    verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("iterator_next_track"),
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
fn iterator_next_is_suite1_pilot() {
    assert!(
        is_suite1_pilot_mir_op(&MirOp::IteratorNext),
        "C-3ea: IteratorNext must be suite1 pilot"
    );
}

#[test]
fn empty_iterator_next_mir076_via_c3d() {
    // Track-through on suite1: empty IteratorNext → MIR076 (not MIR004).
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::IteratorNext, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("MIR076 via C-3d");
    assert_eq!(err.code.as_deref(), Some("MIR076"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("IteratorNext") && text.contains("underflow"),
        "{text}"
    );
}

#[test]
fn empty_iterator_next_still_mir076_via_c3bx() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", vec![MirOp::IteratorNext, MirOp::Return])],
        ..Default::default()
    };
    let err = verify_mir_iterator_next_stack_floor(&mir).expect_err("MIR076");
    assert_eq!(err.code.as_deref(), Some("MIR076"), "{err}");
}

#[test]
fn const_then_iterator_next_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::ConstI32(1), MirOp::IteratorNext, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("ConstI32; IteratorNext");
}

#[test]
fn iterator_next_then_array_build_mir017() {
    // Track-through: Const → 1; IteratorNext → 1; ArrayBuild(3) needs 3 → MIR017.
    // Before C-3ea, IteratorNext abandoned the stream (false green).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::IteratorNext,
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
fn catch_still_abandons_before_iterator_next() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::Catch, MirOp::IteratorNext, MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_stack_floor(&mir).expect("Catch abandons");
}

#[test]
fn compile_from_mir_rejects_empty_iterator_next() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::IteratorNext, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("MIR076 via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR076"), "{err}");
}

#[test]
fn suite1_and_stack_effect_symbols() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs")).expect("types");
    assert!(
        types.contains("MirOp::IteratorNext")
            && types.contains("is_suite1_pilot_mir_op")
            && types.contains("C-3ea"),
        "suite1 must list IteratorNext (C-3ea)"
    );
    let stack = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_stack_floor.rs"))
        .expect("stack floor");
    assert!(
        stack.contains("MirOp::IteratorNext")
            && (stack.contains(
                "Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot { .. } | MirOp::NumericCast { .. } | MirOp::ArrSorted | MirOp::MakeIterator | MirOp::ActorRegister | MirOp::TaskJoin | MirOp::AwaitSuspend { .. } | MirOp::IteratorNext | MirOp::CallClosure"
            ) || stack.contains(
                "Print | MirOp::ToStr | MirOp::Not | MirOp::Neg { .. } | MirOp::BitNot { .. } | MirOp::NumericCast { .. } | MirOp::ArrSorted | MirOp::MakeIterator | MirOp::ActorRegister | MirOp::TaskJoin | MirOp::AwaitSuspend { .. } | MirOp::IteratorNext"
            ) || stack.contains("MirOp::IteratorNext => Some((1, 1))")),
        "C-3d stack_effect must treat IteratorNext as (1,1)"
    );
    assert!(
        stack.contains("MIR076") && stack.contains("C-3ea"),
        "C-3d must special-case IteratorNext underflow → MIR076"
    );
}
