//! HostFn arity pilot expand6 — MIR081 covers Channel*/OsDisk*/Process* (pop≥1).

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
fn expand6_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::ChannelCreate, 1, 1),
        (HostFnId::ChannelTryRecv, 1, 1),
        (HostFnId::ChannelRecv, 1, 1),
        (HostFnId::ChannelClose, 1, 1),
        (HostFnId::ChannelLength, 1, 1),
        (HostFnId::ChannelCapacity, 1, 1),
        (HostFnId::ChannelSend, 2, 1),
        (HostFnId::ChannelTrySend, 2, 1),
        (HostFnId::OsDiskTotal, 1, 1),
        (HostFnId::OsDiskAvailable, 1, 1),
        (HostFnId::ProcessEnv, 1, 1),
        (HostFnId::ProcessWait, 1, 1),
        (HostFnId::ProcessBuilderSpawn, 1, 1),
        (HostFnId::ProcessExec, 2, 1),
        (HostFnId::ProcessSpawn, 2, 1),
        (HostFnId::ProcessBuilderCwd, 2, 1),
        (HostFnId::ProcessBuilderCreate, 2, 1),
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
fn expand6_pilot_count_at_least_129() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 129, "pilot size {n} < 129 after expand6");
}

#[test]
fn channel_create_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::ChannelCreate)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ChannelCreate");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn process_env_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::ProcessEnv)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ProcessEnv");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn channel_send_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ChannelSend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ChannelSend");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn channel_create_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ChannelCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ChannelCreate ok");
}

#[test]
fn channel_send_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::ChannelSend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ChannelSend ok");
}

#[test]
fn process_exec_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::ProcessExec)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ProcessExec ok");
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
    assert_eq!(host_fn_arity(idx(HostFnId::ChannelRecvAsync)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::ChannelSelect)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::OsCpuCount)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::ProcessArgs)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::UrlBuild)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::ProcessBuilderEnv)), None);
}
