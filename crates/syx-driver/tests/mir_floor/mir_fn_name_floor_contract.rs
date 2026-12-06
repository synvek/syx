//! MIR function-name floor fail-closed (MIR025).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_fn_name_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("fn_name"),
        decls: vec![],
    }
}

fn flat_fn(name: &str) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count: 0,
        local_count: 0,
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
fn rejects_empty_name() {
    let mir = MirModule {
        functions: vec![flat_fn("")],
        ..Default::default()
    };
    let err = verify_mir_fn_name_floor(&mir).expect_err("empty name");
    assert_eq!(err.code.as_deref(), Some("MIR025"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("empty") && text.contains("name"),
        "{text}"
    );
}

#[test]
fn non_empty_name_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("main"), flat_fn("g")],
        ..Default::default()
    };
    verify_mir_fn_name_floor(&mir).expect("names");
}

#[test]
fn empty_module_ok() {
    verify_mir_fn_name_floor(&MirModule::default()).expect("empty");
}

#[test]
fn compile_from_mir_rejects_empty_name() {
    let mir = MirModule {
        functions: vec![flat_fn("")],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("empty name via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR025"), "{err}");
}

#[test]
fn compile_from_mir_accepts_name() {
    let mir = MirModule {
        functions: vec![flat_fn("main")],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_pop_stack() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(
        facade.contains("verify_mir_layout_floor"),
        "verify_mir must sequence verify_mir_layout_floor"
    );
}
