//! HostFn arity pilot expand33 — MIR081 covers zero-pop (0,1) shape window.

use smol_str::SmolStr;
use syx_mir::{
    verify_mir_call_host_arity_floor, MirFunction, MirInstr, MirModule, MirOp,
};
use syx_stdlib::{host_fn_arity, host_fn_index, HostFnId};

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

fn idx(id: HostFnId) -> u32 {
    host_fn_index(id)
}

#[test]
fn expand33_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::HasherNew, 0, 1),
        (HostFnId::MutexCreate, 0, 1),
        (HostFnId::StringBuilderNew, 0, 1),
        (HostFnId::DateTimeNow, 0, 1),
        (HostFnId::RandomNextUInt64, 0, 1),
        (HostFnId::ProcessArgs, 0, 1),
        (HostFnId::OsCpuCount, 0, 1),
        (HostFnId::ReadLine, 0, 1),
        (HostFnId::TaskGroupCreate, 0, 1),
        (HostFnId::SynuiAppCreate, 0, 1),
        (HostFnId::SynuiPump, 0, 1),
        (HostFnId::SynuiRun, 0, 1),
        (HostFnId::JsonStreamOpenWriter, 0, 1),
        (HostFnId::JsonStreamOpenReader, 0, 1),
        (HostFnId::SqlBeginTransaction, 0, 1),
        (HostFnId::SqlCommitTransaction, 0, 1),
    ];
    for &(id, pop, push) in samples {
        assert_eq!(
            host_fn_arity(idx(id)),
            Some((pop, push)),
            "{id:?} arity"
        );
    }
}

#[test]
fn expand33_pilot_count_at_least_557() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 557, "pilot size {n} < 557 after expand33");
}

#[test]
fn hasher_new_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallHost(idx(HostFnId::HasherNew)), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("HasherNew zero-pop ok");
}

#[test]
fn string_builder_new_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::CallHost(idx(HostFnId::StringBuilderNew)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("StringBuilderNew zero-pop ok");
}

#[test]
fn select_tag_underflow_mir081() {
    // Negative MIR081 pin: reuse pop≥1 host already in table (zero-pop cannot underflow).
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SelectTag)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SelectTag");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn unknown_arity_still_abandons() {
    assert_eq!(host_fn_arity(u32::MAX), None);
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallHost(u32::MAX), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("unknown abandon");
}

#[test]
fn excluded_hosts_remain_none() {
    assert_eq!(host_fn_arity(idx(HostFnId::ChannelSelect)), None);
}
