//! HostFn arity pilot expand37 — MIR081 covers void shape window (0,0)/(1,0)/(2,0).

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
fn expand37_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::HttpShutdown, 0, 0),
        (HostFnId::ServiceBoot, 0, 0),
        (HostFnId::ServiceSeal, 0, 0),
        (HostFnId::ServiceReset, 0, 0),
        (HostFnId::ServiceDestroy, 0, 0),
        (HostFnId::ServiceBeginRequest, 0, 0),
        (HostFnId::ServiceEndRequest, 0, 0),
        (HostFnId::SqlClose, 1, 0),
        (HostFnId::SqlBeginTransactionOn, 1, 0),
        (HostFnId::SqlCommitTransactionOn, 1, 0),
        (HostFnId::SqlRollbackTransactionOn, 1, 0),
        (HostFnId::ServiceRunInRequest, 1, 0),
        (HostFnId::ServiceSetProfile, 1, 0),
        (HostFnId::ServiceRegister, 2, 0),
        (HostFnId::ServiceAddDep, 2, 0),
        (HostFnId::ServicePut, 2, 0),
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
fn expand37_pilot_count_at_least_621() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 621, "pilot size {n} < 621 after expand37");
}

#[test]
fn sql_close_empty_stack_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SqlClose)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SqlClose");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn http_shutdown_empty_stack_ok() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::CallHost(idx(HostFnId::HttpShutdown)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("HttpShutdown zero-pop void ok");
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
