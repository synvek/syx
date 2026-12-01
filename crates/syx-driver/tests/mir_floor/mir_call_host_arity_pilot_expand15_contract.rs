//! HostFn arity pilot expand15 — MIR081 covers Profiler rematch + TraceStart + Log*Fields + Value fill.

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
fn expand15_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::ProfilerStop, 1, 1),
        (HostFnId::ProfilerElapsed, 1, 1),
        (HostFnId::ProfilerReset, 1, 1),
        (HostFnId::ProfilerCpuStart, 1, 1),
        (HostFnId::ProfilerCpuStop, 1, 1),
        (HostFnId::ProfilerCpuElapsed, 1, 1),
        (HostFnId::TraceStart, 1, 1),
        (HostFnId::LogInfoFields, 2, 1),
        (HostFnId::LogDebugFields, 2, 1),
        (HostFnId::LogWarnFields, 2, 1),
        (HostFnId::LogErrorFields, 2, 1),
        (HostFnId::ValueDescription, 1, 1),
        (HostFnId::ValueDebugDescription, 1, 1),
        (HostFnId::ValueCompare, 2, 1),
        (HostFnId::ObjectIdentifier, 1, 1),
        (HostFnId::CharacterIsSingleScalar, 1, 1),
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
fn expand15_pilot_count_at_least_276() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 276, "pilot size {n} < 276 after expand15");
}

#[test]
fn profiler_stop_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::ProfilerStop)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ProfilerStop");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn trace_start_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::TraceStart)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("TraceStart");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn log_info_fields_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::LogInfoFields)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("LogInfoFields");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn value_compare_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ValueCompare)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ValueCompare");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn profiler_stop_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ProfilerStop)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ProfilerStop ok");
}

#[test]
fn trace_start_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::TraceStart)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TraceStart ok");
}

#[test]
fn log_info_fields_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::LogInfoFields)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("LogInfoFields ok");
}

#[test]
fn value_compare_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::ValueCompare)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ValueCompare ok");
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
