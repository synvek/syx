//! HostFn arity pilot expand35 — MIR081 covers continued zero-pop (0,1) shape window.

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
fn expand35_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::TraceCurrent, 0, 1),
        (HostFnId::TraceContextLine, 0, 1),
        (HostFnId::LogMinLevel, 0, 1),
        (HostFnId::LogPolicy, 0, 1),
        (HostFnId::MetricsPolicy, 0, 1),
        (HostFnId::TracePolicy, 0, 1),
        (HostFnId::ProfilerSnapshot, 0, 1),
        (HostFnId::ProfilerPolicy, 0, 1),
        (HostFnId::SyncPolicy, 0, 1),
        (HostFnId::SemaphorePolicy, 0, 1),
        (HostFnId::OsUserName, 0, 1),
        (HostFnId::OsLoadAverage, 0, 1),
        (HostFnId::OsPrimaryIpv4, 0, 1),
        (HostFnId::SynuiRenderFingerprint, 0, 1),
        (HostFnId::VmNativeGcCount, 0, 1),
        (HostFnId::VmNativeGcCollect, 0, 1),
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
fn expand35_pilot_count_at_least_589() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 589, "pilot size {n} < 589 after expand35");
}

#[test]
fn trace_current_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallHost(idx(HostFnId::TraceCurrent)), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TraceCurrent zero-pop ok");
}

#[test]
fn os_user_name_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallHost(idx(HostFnId::OsUserName)), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("OsUserName zero-pop ok");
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
