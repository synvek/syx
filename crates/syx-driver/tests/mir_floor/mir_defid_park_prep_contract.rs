//! DefId / stable-identity strategy park-prep — all-None OK; MIR010/MIR082 reused; Call stays name-based.

use smol_str::SmolStr;
use syx_mir::{
    verify_mir_def_floor, verify_mir_def_fn_consistency_floor,
    verify_mir_def_fn_consistency_floor_functions, MirFnIndex, MirFunction, MirInstr, MirModule,
    MirOp,
};

fn flat_fn(name: &str, owner: Option<u32>) -> MirFunction {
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
        owner_module: owner,
    }
}

/// Stdlib-style: multi-fn module, all `owner_module: None`, must not false-fail.
#[test]
fn stdlib_style_all_none_passes_def_and_consistency() {
    let mir = MirModule {
        functions: vec![
            flat_fn("Array_init", None),
            flat_fn("Dict_init", None),
            flat_fn("helper", None),
        ],
        module_names: vec![SmolStr::new("stdlib"), SmolStr::new("app")],
        ..Default::default()
    };
    verify_mir_def_floor(&mir).expect("all None def floor");
    verify_mir_def_fn_consistency_floor(&mir).expect("all None consistency");
}

#[test]
fn oob_owner_still_mir010() {
    let mir = MirModule {
        functions: vec![flat_fn("bad", Some(0))],
        module_names: vec![],
        ..Default::default()
    };
    let err = verify_mir_def_floor(&mir).expect_err("OOB");
    assert_eq!(err.code.as_deref(), Some("MIR010"), "{err}");
}

#[test]
fn owned_fn_index_mismatch_still_mir082() {
    let mir = MirModule {
        functions: vec![flat_fn("owned", Some(0))],
        module_names: vec![SmolStr::new("app")],
        ..Default::default()
    };
    let stale = MirFnIndex::build_from_names([SmolStr::new("other")].iter()).expect("stale");
    let err = verify_mir_def_fn_consistency_floor_functions(
        &stale,
        mir.module_names.len(),
        mir.functions.iter(),
    )
    .expect_err("missing");
    assert_eq!(err.code.as_deref(), Some("MIR082"), "{err}");
}

/// Park boundary: Call remains name-based; no Call(ModuleId) variant in MirOp.
#[test]
fn call_remains_name_based_no_module_id_variant() {
    let op = MirOp::Call(SmolStr::new("foo"));
    match op {
        MirOp::Call(name) => assert_eq!(name.as_str(), "foo"),
        other => panic!("expected name Call, got {other:?}"),
    }

    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root");
    let mir_types = std::fs::read_to_string(root.join("crates/syx-mir/src/mir_types.rs"))
        .expect("mir_types.rs");
    // Variant form (not honesty comments that mention Call(ModuleId) as parked).
    assert!(
        mir_types.contains("    Call(SmolStr),"),
        "Call should remain name/SmolStr-based"
    );
    assert!(
        !mir_types.contains("CallModule(")
            && !mir_types.contains("CallModuleId")
            && !mir_types.contains("    Call(ModuleId"),
        "Call(ModuleId) IR still parked"
    );
}
