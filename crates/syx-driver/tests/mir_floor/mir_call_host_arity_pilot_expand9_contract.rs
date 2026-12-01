//! HostFn arity pilot expand9 — MIR081 covers MathFloat32 rematch + File chunk + SemaphoreSignalQuiet.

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
fn expand9_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::MathFloat32Ceil, 1, 1),
        (HostFnId::MathFloat32Round, 1, 1),
        (HostFnId::MathFloat32Trunc, 1, 1),
        (HostFnId::MathFloat32Asin, 1, 1),
        (HostFnId::MathFloat32Acos, 1, 1),
        (HostFnId::MathFloat32Atan, 1, 1),
        (HostFnId::MathFloat32Log2, 1, 1),
        (HostFnId::MathFloat32Log10, 1, 1),
        (HostFnId::MathFloat32Exp2, 1, 1),
        (HostFnId::MathFloat32Cbrt, 1, 1),
        (HostFnId::MathFloat32Sinh, 1, 1),
        (HostFnId::MathFloat32Pow, 2, 1),
        (HostFnId::MathFloat32Hypot, 2, 1),
        (HostFnId::MathFloat32Atan2, 2, 1),
        (HostFnId::FileReadChunk, 2, 1),
        (HostFnId::FileWriteChunk, 2, 1),
        (HostFnId::SemaphoreSignalQuiet, 1, 1),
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
fn expand9_pilot_count_at_least_180() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 180, "pilot size {n} < 180 after expand9");
}

#[test]
fn math_float32_ceil_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::MathFloat32Ceil)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloat32Ceil");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn semaphore_signal_quiet_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::SemaphoreSignalQuiet)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SemaphoreSignalQuiet");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn file_read_chunk_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::FileReadChunk)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("FileReadChunk");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_pow_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32Pow)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloat32Pow");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_ceil_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32Ceil)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32Ceil ok");
}

#[test]
fn file_read_chunk_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::FileReadChunk)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("FileReadChunk ok");
}

#[test]
fn math_float32_pow_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::MathFloat32Pow)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32Pow ok");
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
