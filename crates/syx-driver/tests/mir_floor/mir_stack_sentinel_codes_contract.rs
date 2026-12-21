//! P1-1b: parameterized sentinel underflow codes via unified `verify_mir_stack_floor`.

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    mir_op_underflow_code, verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("stack_sentinel"),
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

fn cases() -> Vec<(MirOp, &'static str)> {
    vec![
        (MirOp::Pop, "MIR024"),
        (MirOp::Dup, "MIR032"),
        (MirOp::ToStr, "MIR033"),
        (MirOp::Not, "MIR034"),
        (MirOp::Neg { kind: 0 }, "MIR035"),
        (MirOp::BitNot { kind: 0 }, "MIR036"),
        (MirOp::NumericCast { from: 0, to: 0 }, "MIR037"),
        (MirOp::MakeClosure(SmolStr::new("f"), 1), "MIR038"),
        (MirOp::BitAnd { kind: 0 }, "MIR039"),
        (MirOp::BitOr { kind: 0 }, "MIR040"),
        (MirOp::BitXor { kind: 0 }, "MIR041"),
        (MirOp::Shl { kind: 0 }, "MIR042"),
        (MirOp::Shr { kind: 0 }, "MIR043"),
        (MirOp::Mod { kind: 0 }, "MIR044"),
        (MirOp::Eq, "MIR045"),
        (MirOp::Ne, "MIR046"),
        (MirOp::Lt { kind: 0 }, "MIR047"),
        (MirOp::Le { kind: 0 }, "MIR048"),
        (MirOp::Gt { kind: 0 }, "MIR049"),
        (MirOp::Ge { kind: 0 }, "MIR050"),
        (MirOp::And, "MIR051"),
        (MirOp::Or, "MIR052"),
        (MirOp::ConcatStr, "MIR053"),
        (MirOp::ValueEq, "MIR054"),
        (MirOp::ValueNe, "MIR055"),
        (MirOp::RefEq, "MIR056"),
        (MirOp::RefNe, "MIR057"),
        (MirOp::ArrayGet, "MIR058"),
        (MirOp::ObjectGet, "MIR059"),
        (MirOp::ArraySet, "MIR060"),
        (MirOp::ObjectSet, "MIR061"),
        (MirOp::OpaqueValueEq, "MIR062"),
        (MirOp::StoreGlobal(0), "MIR063"),
        (MirOp::ArrSorted, "MIR064"),
        (MirOp::CallIndirect(0), "MIR065"),
        (MirOp::ActorRegister, "MIR066"),
        (MirOp::MakeIterator, "MIR067"),
        (MirOp::TaskJoin, "MIR068"),
        (
            MirOp::AwaitSuspend {
                resume_fn: 0,
                state: 0,
            },
            "MIR069",
        ),
        (MirOp::Throw, "MIR070"),
        (MirOp::ReturnErr, "MIR071"),
        (MirOp::JumpIfNil(0), "MIR074"),
        (MirOp::IteratorNext, "MIR076"),
        (MirOp::CallClosure(0), "MIR079"),
        (MirOp::ArrayBuild(1), "MIR017"),
    ]
}

#[test]
fn underflow_code_table_matches_ssot() {
    for (op, code) in cases() {
        assert_eq!(
            mir_op_underflow_code(&op),
            Some(code),
            "SSOT mismatch for {op:?}"
        );
    }
}

#[test]
fn flat_sentinel_underflows_report_dedicated_codes() {
    for (op, code) in cases() {
        let mir = MirModule {
            functions: vec![flat_fn("bad", vec![op.clone(), MirOp::Return])],
            ..Default::default()
        };
        let err = verify_mir_stack_floor(&mir).expect_err(&format!("{op:?}"));
        assert_eq!(err.code.as_deref(), Some(code), "{op:?}: {err}");
        let text = format!("{err}");
        assert!(text.contains("stack underflow"), "{text}");
        assert!(!text.contains("C-3"), "window id leaked: {text}");
    }
}

#[test]
fn compile_from_mir_rejects_empty_dup() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Dup, MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("Dup underflow");
    assert_eq!(err.code.as_deref(), Some("MIR032"), "{err}");
    assert!(!format!("{err}").contains("C-3"), "{err}");
}
