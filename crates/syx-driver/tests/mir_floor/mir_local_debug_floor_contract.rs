//! MIR local debug metadata floor fail-closed (MIR018).

use smol_str::SmolStr;
use syx_ast::Module;
use syx_codegen::{CodeGenerator, CompiledProgram};
use syx_mir::{
    verify_mir_local_debug_floor, MirFunction, MirInstr, MirModule, MirOp,
};

fn empty_module() -> Module {
    Module {
        name: SmolStr::new("local_debug"),
        decls: vec![],
    }
}

fn flat_fn(
    name: &str,
    local_count: u32,
    local_names: Vec<SmolStr>,
    local_types: Vec<SmolStr>,
) -> MirFunction {
    MirFunction {
        name: SmolStr::new(name),
        param_count: 0,
        local_count,
        entry: 0,
        blocks: vec![],
        instructions: vec![MirInstr {
            dest: None,
            op: MirOp::Return,
            span: None,
        }],
        local_names,
        local_types,
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

#[test]
fn rejects_names_mismatch() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            2,
            vec![SmolStr::new("only")],
            vec![],
        )],
        ..Default::default()
    };
    let err = verify_mir_local_debug_floor(&mir).expect_err("names");
    assert_eq!(err.code.as_deref(), Some("MIR018"), "{err}");
    let text = format!("{err}");
    assert!(
        text.contains("local_names") && text.contains("local_count"),
        "{text}"
    );
}

#[test]
fn rejects_types_mismatch() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            1,
            vec![],
            vec![SmolStr::new("Int"), SmolStr::new("extra")],
        )],
        ..Default::default()
    };
    let err = verify_mir_local_debug_floor(&mir).expect_err("types");
    assert_eq!(err.code.as_deref(), Some("MIR018"), "{err}");
    assert!(format!("{err}").contains("local_types"));
}

#[test]
fn equal_len_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            2,
            vec![SmolStr::new("a"), SmolStr::new("b")],
            vec![SmolStr::new("Int"), SmolStr::new("Int")],
        )],
        ..Default::default()
    };
    verify_mir_local_debug_floor(&mir).expect("equal");
}

#[test]
fn empty_vectors_ok() {
    let mir = MirModule {
        functions: vec![flat_fn("ok", 3, vec![], vec![])],
        ..Default::default()
    };
    verify_mir_local_debug_floor(&mir).expect("stripped");
}

#[test]
fn empty_module_ok() {
    verify_mir_local_debug_floor(&MirModule::default()).expect("empty");
}

#[test]
fn compile_from_mir_rejects_mismatch() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "main",
            2,
            vec![SmolStr::new("x")],
            vec![],
        )],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    let err = CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program)
        .expect_err("mismatch via codegen");
    assert_eq!(err.code.as_deref(), Some("MIR018"), "{err}");
}

#[test]
fn compile_from_mir_accepts_empty_debug() {
    let mir = MirModule {
        functions: vec![flat_fn("main", 1, vec![], vec![])],
        ..Default::default()
    };
    let mut program = CompiledProgram::default();
    CodeGenerator::compile_from_mir(&mir, &empty_module(), &mut program).expect("OK");
    assert!(!program.functions.is_empty());
}

#[test]
fn hooks_after_build_stack() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let facade = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_verify.rs"))
        .expect("mir_verify.rs");
    assert!(
        facade.contains("verify_mir_local_meta_floor"),
        "verify_mir must sequence verify_mir_local_meta_floor"
    );
}
