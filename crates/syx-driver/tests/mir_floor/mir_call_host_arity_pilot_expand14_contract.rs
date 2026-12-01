//! HostFn arity pilot expand14 — MIR081 covers thin Simd close + MutexUnlockQuiet + Metrics/ProfilerStart.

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
fn expand14_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SimdI8Popcnt, 1, 1),
        (HostFnId::SimdI8Bitmask, 1, 1),
        (HostFnId::SimdI8AllTrue, 1, 1),
        (HostFnId::SimdI8AnyTrue, 1, 1),
        (HostFnId::SimdI8Extract, 2, 1),
        (HostFnId::SimdI8Shuffle, 2, 1),
        (HostFnId::SimdFromArray, 2, 1),
        (HostFnId::SimdShuffle, 2, 1),
        (HostFnId::MutexUnlockQuiet, 1, 1),
        (HostFnId::MetricsCounterGet, 1, 1),
        (HostFnId::MetricsCounterReset, 1, 1),
        (HostFnId::MetricsGaugeGet, 1, 1),
        (HostFnId::MetricsCounterInc, 2, 1),
        (HostFnId::MetricsGaugeSet, 2, 1),
        (HostFnId::MetricsCounterGetLabels, 2, 1),
        (HostFnId::ProfilerStart, 1, 1),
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
fn expand14_pilot_count_at_least_260() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 260, "pilot size {n} < 260 after expand14");
}

#[test]
fn simd_i8_popcnt_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SimdI8Popcnt)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdI8Popcnt");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn mutex_unlock_quiet_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::MutexUnlockQuiet)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MutexUnlockQuiet");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_from_array_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdFromArray)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdFromArray");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn metrics_counter_inc_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MetricsCounterInc)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MetricsCounterInc");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_i8_popcnt_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdI8Popcnt)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdI8Popcnt ok");
}

#[test]
fn mutex_unlock_quiet_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MutexUnlockQuiet)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MutexUnlockQuiet ok");
}

#[test]
fn simd_from_array_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SimdFromArray)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdFromArray ok");
}

#[test]
fn metrics_counter_inc_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::MetricsCounterInc)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MetricsCounterInc ok");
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
