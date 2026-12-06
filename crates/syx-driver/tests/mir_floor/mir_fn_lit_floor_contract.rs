//! MIR CallWitness / AwaitSuspend.resume_fn fn-lit OOB floor fail-closed (MIR015).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_fn_lit_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("fn_lit"),
        decls: vec![],
    }
}

fn flat_fn(name: &str, ops: Vec<MirOp>) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count: 0,
        local_count: 0,
        entry: 0,
        blocks: vec![],
        instructions: ops
            .into_iter()
            .map(|op| MirInstr {
                dest: None,
                op,
                span: None,
            })
            .collect(),
        local_names: vec![],
        local_types: vec![],
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

#[test]
fn rejects_call_witness_oob() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallWitness(0, 1), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_fn_lit_floor(&mir).expect_err("method OOB");
    assert_eq!(err.code.as_deref(), Some("MIR015"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("CallWitness"),
        "{text}"
    );
}

#[test]
fn rejects_await_resume_oob() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::AwaitSuspend {
                    resume_fn: 99,
                    state: 0,
                },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_fn_lit_floor(&mir).expect_err("resume OOB");
    assert_eq!(err.code.as_deref(), Some("MIR015"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("AwaitSuspend") && text.contains("resume_fn"),
        "{text}"
    );
}

#[test]
fn call_witness_in_range_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallWitness(0, 0), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_fn_lit_floor(&mir).expect("in range");
}

#[test]
fn await_resume_zero_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::AwaitSuspend {
                    resume_fn: 0,
                    state: 0,
                },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_fn_lit_floor(&mir).expect("resume 0");
}

#[test]
fn empty_ok() {
    verify_mir_fn_lit_floor(&MirModule::default()).expect("empty");
}

#[test]
fn compile_from_mir_rejects_await_oob() {
    // C-3dz: AwaitSuspend is suite1 Δ=(1,1); empty stack hits MIR069 before MIR015.
    // Supply a value so stack floor passes; resume_fn OOB remains MIR015 (orthogonal).
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            vec![
                MirOp::ConstI32(1),
                MirOp::AwaitSuspend {
                    resume_fn: 5,
                    state: 0,
                },
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("resume OOB via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR015"), "{err}");
}

#[test]
fn compile_from_mir_accepts_no_fn_lit() {
    let mir = MirModule {
        functions: vec![flat_fn("main", vec![MirOp::Return])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_param_local() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(facade.contains("verify_mir_fn_lit_floor"), "facade/wiring must mention verify_mir_fn_lit_floor");
}
