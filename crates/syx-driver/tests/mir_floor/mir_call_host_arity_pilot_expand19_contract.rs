//! HostFn arity pilot expand19 — MIR081 covers Weak + Array thin + HttpBodyStream + scalars.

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
fn expand19_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::WeakFrom, 1, 1),
        (HostFnId::WeakLoad, 1, 1),
        (HostFnId::WeakAlive, 1, 1),
        (HostFnId::ArrayAppend, 2, 1),
        (HostFnId::ArrayBinarySearch, 2, 1),
        (HostFnId::ArrayChunked, 2, 1),
        (HostFnId::ArrayZip, 2, 1),
        (HostFnId::ArraySortBy, 2, 1),
        (HostFnId::ArrayFlatMap, 2, 1),
        (HostFnId::HttpBodyStreamOpen, 1, 1),
        (HostFnId::HttpBodyStreamOpenOpts, 2, 1),
        (HostFnId::HttpBodyStreamReadChunk, 2, 1),
        (HostFnId::HttpBodyStreamClose, 1, 1),
        (HostFnId::StringCharAt, 2, 1),
        (HostFnId::IntFromString, 1, 1),
        (HostFnId::TcpHandleRefcount, 1, 1),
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
fn expand19_pilot_count_at_least_340() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 340, "pilot size {n} < 340 after expand19");
}

#[test]
fn weak_load_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::WeakLoad)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("WeakLoad");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn http_body_stream_open_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::HttpBodyStreamOpen)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("HttpBodyStreamOpen");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn array_append_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ArrayAppend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ArrayAppend");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn http_body_stream_read_chunk_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::HttpBodyStreamReadChunk)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("HttpBodyStreamReadChunk");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn weak_load_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::WeakLoad)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("WeakLoad ok");
}

#[test]
fn http_body_stream_open_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::HttpBodyStreamOpen)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("HttpBodyStreamOpen ok");
}

#[test]
fn array_append_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::ArrayAppend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ArrayAppend ok");
}

#[test]
fn http_body_stream_read_chunk_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::HttpBodyStreamReadChunk)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("HttpBodyStreamReadChunk ok");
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
