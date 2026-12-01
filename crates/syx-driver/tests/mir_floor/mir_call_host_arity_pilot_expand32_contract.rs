//! HostFn arity pilot expand32 — MIR081 covers graduated push=1 pins + SelectTag/TcpReadAsync.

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
fn expand32_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::FileWithOpen, 3, 1),
        (HostFnId::MathFloatMulAdd, 3, 1),
        (HostFnId::MathFloat32MulAdd, 3, 1),
        (HostFnId::UrlBuild, 3, 1),
        (HostFnId::DateTimeFormatWithTimezone, 3, 1),
        (HostFnId::ProcessBuilderEnv, 3, 1),
        (HostFnId::SimdLoadFromArray, 3, 1),
        (HostFnId::SelectTag, 3, 1),
        (HostFnId::TcpReadAsync, 2, 1),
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
fn expand32_pilot_count_at_least_541() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 541, "pilot size {n} < 541 after expand32");
}

#[test]
fn select_tag_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SelectTag)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SelectTag");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn file_with_open_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::FileWithOpen)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("FileWithOpen");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn tcp_read_async_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::TcpReadAsync)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("TcpReadAsync");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn select_tag_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::CallHost(idx(HostFnId::SelectTag)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SelectTag ok");
}

#[test]
fn file_with_open_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::CallHost(idx(HostFnId::FileWithOpen)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("FileWithOpen ok");
}

#[test]
fn tcp_read_async_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::TcpReadAsync)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TcpReadAsync ok");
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
