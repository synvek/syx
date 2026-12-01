//! HostFn arity pilot expand36 — MIR081 covers leftover zero-pop (0,1) Task*/Actor*/Policy getters.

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
fn expand36_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::TaskWorkerCount, 0, 1),
        (HostFnId::TaskQueueCapacity, 0, 1),
        (HostFnId::TaskRejectPolicy, 0, 1),
        (HostFnId::TaskCorePoolSize, 0, 1),
        (HostFnId::TaskMaximumPoolSize, 0, 1),
        (HostFnId::TaskKeepAliveMs, 0, 1),
        (HostFnId::TaskLiveWorkerCount, 0, 1),
        (HostFnId::TaskLiveCount, 0, 1),
        (HostFnId::ActorMaxActors, 0, 1),
        (HostFnId::ActorMailboxCapacity, 0, 1),
        (HostFnId::ActorSharedPoolEnabled, 0, 1),
        (HostFnId::ActorSharedPoolSize, 0, 1),
        (HostFnId::ActorReentrancyPolicy, 0, 1),
        (HostFnId::IsolationPolicy, 0, 1),
        (HostFnId::BlockingPoolSize, 0, 1),
        (HostFnId::IoAdapterPolicy, 0, 1),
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
fn expand36_pilot_count_at_least_605() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 605, "pilot size {n} < 605 after expand36");
}

#[test]
fn task_worker_count_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::CallHost(idx(HostFnId::TaskWorkerCount)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TaskWorkerCount zero-pop ok");
}

#[test]
fn isolation_policy_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::CallHost(idx(HostFnId::IsolationPolicy)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("IsolationPolicy zero-pop ok");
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
