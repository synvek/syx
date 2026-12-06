//! MIR param_count ≤ local_count metadata floor fail-closed (MIR014).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_param_local_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("param_local"),
        decls: vec![],
    }
}

fn flat_fn(name: &str, param_count: u32, local_count: u32) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count,
        local_count,
        entry: 0,
        blocks: vec![],
        instructions: vec![MirInstr {
            dest: None,
            op: MirOp::Return,
            span: None,
        }],
        local_names: vec![],
        local_types: vec![],
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

#[test]
fn rejects_param_gt_local() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", 2, 1)],
        ..Default::default()
    };
    let err = verify_mir_param_local_floor(&mir).expect_err("param > local");
    assert_eq!(err.code.as_deref(), Some("MIR014"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("param_count") && text.contains("local_count"),
        "{text}"
    );
}

#[test]
fn param_le_local_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("ok", 2, 2), flat_fn("ok2", 1, 3)],
        ..Default::default()
    };
    verify_mir_param_local_floor(&mir).expect("param <= local");
}

#[test]
fn zero_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("ok", 0, 0)],
        ..Default::default()
    };
    verify_mir_param_local_floor(&mir).expect("zero");
}

#[test]
fn empty_ok() {
    verify_mir_param_local_floor(&MirModule::default()).expect("empty");
}

#[test]
fn compile_from_mir_rejects_param_gt_local() {
    let mir = MirModule {
        functions: vec![flat_fn("main", 3, 1)],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("param > local via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR014"), "{err}");
}

#[test]
fn compile_from_mir_accepts_param_le_local() {
    let mir = MirModule {
        functions: vec![flat_fn("main", 1, 2)],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_call_host() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(
        facade.contains("verify_mir_local_meta_floor"),
        "verify_mir must sequence verify_mir_local_meta_floor"
    );
}
