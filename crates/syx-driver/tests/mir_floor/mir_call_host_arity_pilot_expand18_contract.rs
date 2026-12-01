//! HostFn arity pilot expand18 — MIR081 covers Child + Encoding Gzip/Zstd + Dns.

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
fn expand18_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::ChildWait, 1, 1),
        (HostFnId::ChildKill, 1, 1),
        (HostFnId::ChildStdout, 1, 1),
        (HostFnId::ChildStderr, 1, 1),
        (HostFnId::ChildStdin, 1, 1),
        (HostFnId::ChildPipeClose, 1, 1),
        (HostFnId::ChildWaitTimeout, 2, 1),
        (HostFnId::ChildSignal, 2, 1),
        (HostFnId::ChildPipeReadChunk, 2, 1),
        (HostFnId::ChildPipeWrite, 2, 1),
        (HostFnId::EncodingGzipCompress, 1, 1),
        (HostFnId::EncodingGzipDecompress, 1, 1),
        (HostFnId::EncodingZstdCompress, 1, 1),
        (HostFnId::EncodingZstdDecompress, 1, 1),
        (HostFnId::DnsResolve, 1, 1),
        (HostFnId::DnsResolveIp, 1, 1),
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
fn expand18_pilot_count_at_least_324() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 324, "pilot size {n} < 324 after expand18");
}

#[test]
fn child_wait_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::ChildWait)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ChildWait");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn encoding_gzip_compress_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::EncodingGzipCompress)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("EncodingGzipCompress");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn child_wait_timeout_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ChildWaitTimeout)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ChildWaitTimeout");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn child_pipe_write_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ChildPipeWrite)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ChildPipeWrite");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn child_wait_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ChildWait)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ChildWait ok");
}

#[test]
fn encoding_gzip_compress_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::EncodingGzipCompress)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("EncodingGzipCompress ok");
}

#[test]
fn child_wait_timeout_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::ChildWaitTimeout)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ChildWaitTimeout ok");
}

#[test]
fn child_pipe_write_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::ChildPipeWrite)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ChildPipeWrite ok");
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
