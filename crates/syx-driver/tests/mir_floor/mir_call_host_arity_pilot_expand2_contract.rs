//! C-3cl: HostFn arity pilot expand2 — MIR081 covers Path/Env/Log/Http header/File bytes/TimeSleep.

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
fn expand2_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::PathNormalize, 1, 1),
        (HostFnId::PathExists, 1, 1),
        (HostFnId::PathExtension, 1, 1),
        (HostFnId::PathJoin, 2, 1),
        (HostFnId::EnvGet, 1, 1),
        (HostFnId::EnvSet, 2, 1),
        (HostFnId::LogDebug, 1, 1),
        (HostFnId::LogInfo, 1, 1),
        (HostFnId::LogWarn, 1, 1),
        (HostFnId::LogError, 1, 1),
        (HostFnId::LogSetMinLevel, 1, 1),
        (HostFnId::HttpResponseHeaders, 1, 1),
        (HostFnId::HttpResponseHeader, 2, 1),
        (HostFnId::FileReadBytes, 1, 1),
        (HostFnId::FileWriteBytes, 2, 1),
        (HostFnId::TimeSleepMs, 1, 1),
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
fn expand2_pilot_count_at_least_60() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 60, "pilot size {n} < 60 after C-3cl expand2");
}

#[test]
fn path_normalize_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::PathNormalize)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("PathNormalize");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn log_info_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::LogInfo)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("LogInfo");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn path_join_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::PathJoin)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("PathJoin");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn env_set_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::EnvSet)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("EnvSet");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn http_response_header_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::HttpResponseHeader)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("HttpResponseHeader");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn file_write_bytes_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::FileWriteBytes)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("FileWriteBytes");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn path_normalize_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::PathNormalize)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("PathNormalize ok");
}

#[test]
fn path_join_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::PathJoin)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("PathJoin ok");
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
    assert_eq!(host_fn_arity(idx(HostFnId::HasherNew)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpServe)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpShutdown)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpRequestAsync)), None);
}
