//! HostFn arity pilot expand22 — MIR081 covers TestingTest + Grpc + ResultBuilder + ActorSet + Blocking + Service + ChannelRecvAsync.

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
fn expand22_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::TestingTest, 2, 1),
        (HostFnId::GrpcUnary, 2, 1),
        (HostFnId::GrpcStreamClient, 2, 1),
        (HostFnId::GrpcStreamServer, 2, 1),
        (HostFnId::ResultBuilderBuildArray, 1, 1),
        (HostFnId::ResultBuilderBuildBlock, 2, 1),
        (HostFnId::ActorSetMaxActors, 1, 1),
        (HostFnId::ActorSetMailboxCapacity, 1, 1),
        (HostFnId::ActorSetSharedPoolEnabled, 1, 1),
        (HostFnId::ActorSetSharedPoolSize, 1, 1),
        (HostFnId::BlockingSleep, 1, 1),
        (HostFnId::BlockingPoolSetSize, 1, 1),
        (HostFnId::ServiceResolve, 1, 1),
        (HostFnId::ServiceResolveDynamic, 1, 1),
        (HostFnId::ServiceLazyProxy, 1, 1),
        (HostFnId::ChannelRecvAsync, 1, 1),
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
fn expand22_pilot_count_at_least_388() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 388, "pilot size {n} < 388 after expand22");
}

#[test]
fn service_resolve_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::ServiceResolve)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ServiceResolve");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn actor_set_max_actors_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::ActorSetMaxActors)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("ActorSetMaxActors");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn testing_test_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::TestingTest)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("TestingTest");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn grpc_unary_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GrpcUnary)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GrpcUnary");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn service_resolve_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ServiceResolve)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ServiceResolve ok");
}

#[test]
fn actor_set_max_actors_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::ActorSetMaxActors)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("ActorSetMaxActors ok");
}

#[test]
fn testing_test_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::TestingTest)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TestingTest ok");
}

#[test]
fn grpc_unary_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::GrpcUnary)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GrpcUnary ok");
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
