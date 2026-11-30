//! HostFn arity pilot expand8 — MIR081 covers MathFloat Tgamma/Lgamma + File rematch + sync deepen + MathFloat32 unary slice1.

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
fn expand8_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::MathFloatTgamma, 1, 1),
        (HostFnId::MathFloatLgamma, 1, 1),
        (HostFnId::FileCloseQuiet, 1, 1),
        (HostFnId::FileSeek, 2, 1),
        (HostFnId::FileSymlink, 2, 1),
        (HostFnId::FileChmod, 2, 1),
        (HostFnId::MutexLockWait, 1, 1),
        (HostFnId::SemaphoreTryWait, 1, 1),
        (HostFnId::SemaphoreSignal, 1, 1),
        (HostFnId::MathFloat32Sqrt, 1, 1),
        (HostFnId::MathFloat32Sin, 1, 1),
        (HostFnId::MathFloat32Cos, 1, 1),
        (HostFnId::MathFloat32Tan, 1, 1),
        (HostFnId::MathFloat32Exp, 1, 1),
        (HostFnId::MathFloat32Log, 1, 1),
        (HostFnId::MathFloat32Abs, 1, 1),
        (HostFnId::MathFloat32Floor, 1, 1),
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
fn expand8_pilot_count_at_least_163() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 163, "pilot size {n} < 163 after expand8");
}

#[test]
fn math_float_tgamma_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::MathFloatTgamma)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloatTgamma");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn file_seek_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::FileSeek)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("FileSeek");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn mutex_lock_wait_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::MutexLockWait)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MutexLockWait");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_sqrt_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32Sqrt)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32Sqrt ok");
}

#[test]
fn file_seek_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::FileSeek)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("FileSeek ok");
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
    assert_eq!(host_fn_arity(idx(HostFnId::MathFloatMulAdd)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::MathFloat32MulAdd)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::MutexCreate)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::ChannelSelect)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::ChannelRecvAsync)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::OsCpuCount)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::UrlBuild)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HasherNew)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpServe)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::DateTimeNow)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::RandomNextUInt64)), None);
}