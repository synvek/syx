//! HostFn arity pilot expand34 — MIR081 covers continued zero-pop (0,1) shape window.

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
fn expand34_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SqlRollback, 0, 1),
        (HostFnId::DequeNew, 0, 1),
        (HostFnId::OrderedSetNew, 0, 1),
        (HostFnId::TimeNowMs, 0, 1),
        (HostFnId::InstantNowMs, 0, 1),
        (HostFnId::OsHomeDir, 0, 1),
        (HostFnId::OsHostname, 0, 1),
        (HostFnId::OsMemoryTotal, 0, 1),
        (HostFnId::OsMemoryAvailable, 0, 1),
        (HostFnId::OsUptimeMs, 0, 1),
        (HostFnId::ProcessExitCode, 0, 1),
        (HostFnId::SynuiFingerprint, 0, 1),
        (HostFnId::TestingRunAll, 0, 1),
        (HostFnId::MetricsSnapshot, 0, 1),
        (HostFnId::LogTakeLast, 0, 1),
        (HostFnId::TraceEnd, 0, 1),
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
fn expand34_pilot_count_at_least_573() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 573, "pilot size {n} < 573 after expand34");
}

#[test]
fn deque_new_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallHost(idx(HostFnId::DequeNew)), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("DequeNew zero-pop ok");
}

#[test]
fn time_now_ms_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallHost(idx(HostFnId::TimeNowMs)), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TimeNowMs zero-pop ok");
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
