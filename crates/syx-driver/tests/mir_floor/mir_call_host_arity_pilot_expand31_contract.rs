//! HostFn arity pilot expand31 — MIR081 covers Orm (4,1)+ + rem (3,1)/(4,1)/(6,1).

use smol_str::SmolStr;
use syx_mir::{verify_mir_call_host_arity_floor, MirFunction, MirInstr, MirModule, MirOp};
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
fn expand31_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::OrmFindWhereOn, 4, 1),
        (HostFnId::OrmDeleteWhereOn, 4, 1),
        (HostFnId::OrmUpdateWhere, 5, 1),
        (HostFnId::OrmUpdateWhereOn, 6, 1),
        (HostFnId::UdpSendTo, 4, 1),
        (HostFnId::CryptoPbkdf2, 4, 1),
        (HostFnId::KeyPathGet, 4, 1),
        (HostFnId::KeyPathSet, 4, 1),
        (HostFnId::SqlBindStepOn, 3, 1),
        (HostFnId::SqlBindPreparedOn, 3, 1),
        (HostFnId::TestingExpectEqual, 3, 1),
        (HostFnId::ResultBuilderBuildEither, 3, 1),
        (HostFnId::ResultBuilderBuildOptional, 3, 1),
        (HostFnId::SimdStoreToArray, 3, 1),
        (HostFnId::SimdI8Replace, 3, 1),
        (HostFnId::WasmAtomicAddI32, 3, 1),
        (HostFnId::TlsServe, 6, 1),
    ];
    for &(id, pop, push) in samples {
        assert_eq!(host_fn_arity(idx(id)), Some((pop, push)), "{id:?} arity");
    }
}

#[test]
fn expand31_pilot_count_at_least_532() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 532, "pilot size {n} < 532 after expand31");
}

#[test]
fn orm_find_where_on_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::OrmFindWhereOn)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("OrmFindWhereOn");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn tls_serve_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::TlsServe)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("TlsServe");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn udp_send_to_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::UdpSendTo)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("UdpSendTo");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn orm_find_where_on_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::ConstI32(4),
                MirOp::CallHost(idx(HostFnId::OrmFindWhereOn)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("OrmFindWhereOn ok");
}

#[test]
fn orm_update_where_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::ConstI32(4),
                MirOp::ConstI32(5),
                MirOp::CallHost(idx(HostFnId::OrmUpdateWhere)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("OrmUpdateWhere ok");
}

#[test]
fn tls_serve_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::ConstI32(4),
                MirOp::ConstI32(5),
                MirOp::ConstI32(6),
                MirOp::CallHost(idx(HostFnId::TlsServe)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TlsServe ok");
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
