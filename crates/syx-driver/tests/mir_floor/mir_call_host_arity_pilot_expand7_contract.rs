//! HostFn arity pilot expand7 — MIR081 covers MathFloat rematch + File/Mutex/Semaphore + ProcessExecOutput.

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
fn expand7_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::MathFloatExpm1, 1, 1),
        (HostFnId::MathFloatLog1p, 1, 1),
        (HostFnId::MathFloatAsinh, 1, 1),
        (HostFnId::MathFloatAcosh, 1, 1),
        (HostFnId::MathFloatAtanh, 1, 1),
        (HostFnId::MathFloatNextUp, 1, 1),
        (HostFnId::MathFloatNextDown, 1, 1),
        (HostFnId::MathFloatErf, 1, 1),
        (HostFnId::MathFloatErfc, 1, 1),
        (HostFnId::MathFloatRemainder, 2, 1),
        (HostFnId::ProcessExecOutput, 2, 1),
        (HostFnId::FileReadLink, 1, 1),
        (HostFnId::FileOpen, 2, 1),
        (HostFnId::MutexLock, 1, 1),
        (HostFnId::MutexUnlock, 1, 1),
        (HostFnId::SemaphoreCreate, 1, 1),
        (HostFnId::SemaphoreWait, 1, 1),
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
fn expand7_pilot_count_at_least_146() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 146, "pilot size {n} < 146 after expand7");
}

#[test]
fn math_float_expm1_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::MathFloatExpm1)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloatExpm1");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn mutex_lock_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::MutexLock)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MutexLock");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn file_open_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::FileOpen)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("FileOpen");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn process_exec_output_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ProcessExecOutput)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ProcessExecOutput");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float_expm1_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloatExpm1)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloatExpm1 ok");
}

#[test]
fn file_open_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::FileOpen)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("FileOpen ok");
}

#[test]
fn math_float_remainder_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::MathFloatRemainder)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloatRemainder ok");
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
    assert_eq!(host_fn_arity(idx(HostFnId::MutexCreate)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::MathFloatMulAdd)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::ProcessArgs)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::ChannelRecvAsync)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::UrlBuild)), None);
}
