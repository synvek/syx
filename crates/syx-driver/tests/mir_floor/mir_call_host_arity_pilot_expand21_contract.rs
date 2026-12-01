//! HostFn arity pilot expand21 — MIR081 covers Ws rem + Net thin + AsyncIter + scalars.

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
fn expand21_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::WsConnect, 1, 1),
        (HostFnId::WsConnectAsync, 1, 1),
        (HostFnId::WsSend, 2, 1),
        (HostFnId::WsSendAsync, 2, 1),
        (HostFnId::WsSendProd, 2, 1),
        (HostFnId::NetBackpressure, 1, 1),
        (HostFnId::NetRingBuffer, 1, 1),
        (HostFnId::NetFlowControl, 2, 1),
        (HostFnId::NetSocketWindow, 2, 1),
        (HostFnId::AsyncIterFrom, 1, 1),
        (HostFnId::AsyncIterNext, 1, 1),
        (HostFnId::VmNativeGcMark, 1, 1),
        (HostFnId::WasmSabNew, 1, 1),
        (HostFnId::GcChurnHeap, 1, 1),
        (HostFnId::KvoObserve, 2, 1),
        (HostFnId::TestingAssert, 2, 1),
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
fn expand21_pilot_count_at_least_372() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 372, "pilot size {n} < 372 after expand21");
}

#[test]
fn ws_connect_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::WsConnect)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("WsConnect");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn net_backpressure_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::NetBackpressure)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("NetBackpressure");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn ws_send_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::WsSend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("WsSend");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn net_flow_control_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::NetFlowControl)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("NetFlowControl");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn ws_connect_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::WsConnect)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("WsConnect ok");
}

#[test]
fn net_backpressure_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::NetBackpressure)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("NetBackpressure ok");
}

#[test]
fn ws_send_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::WsSend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("WsSend ok");
}

#[test]
fn net_flow_control_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::NetFlowControl)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("NetFlowControl ok");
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
