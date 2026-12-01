//! HostFn arity pilot expand17 — MIR081 covers StringBuilder/Deque/OrderedSet + Json thin rematch.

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
fn expand17_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::StringBuilderAppend, 2, 1),
        (HostFnId::StringBuilderToString, 1, 1),
        (HostFnId::DequePushBack, 2, 1),
        (HostFnId::DequePushFront, 2, 1),
        (HostFnId::DequePopBack, 1, 1),
        (HostFnId::DequePopFront, 1, 1),
        (HostFnId::DequeCount, 1, 1),
        (HostFnId::DequeIsEmpty, 1, 1),
        (HostFnId::OrderedSetInsert, 2, 1),
        (HostFnId::OrderedSetContains, 2, 1),
        (HostFnId::JsonEncoderEncode, 2, 1),
        (HostFnId::JsonDecoderDecode, 2, 1),
        (HostFnId::JsonStreamFinishWriter, 1, 1),
        (HostFnId::JsonStreamFeed, 2, 1),
        (HostFnId::JsonStreamDecodeNext, 2, 1),
        (HostFnId::JsonStreamCloseReader, 1, 1),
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
fn expand17_pilot_count_at_least_308() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 308, "pilot size {n} < 308 after expand17");
}

#[test]
fn string_builder_to_string_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::StringBuilderToString)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("StringBuilderToString");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn deque_count_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::DequeCount)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("DequeCount");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn string_builder_append_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::StringBuilderAppend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("StringBuilderAppend");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn deque_push_back_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::DequePushBack)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("DequePushBack");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn string_builder_to_string_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::StringBuilderToString)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("StringBuilderToString ok");
}

#[test]
fn deque_count_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::DequeCount)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("DequeCount ok");
}

#[test]
fn string_builder_append_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::StringBuilderAppend)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("StringBuilderAppend ok");
}

#[test]
fn deque_push_back_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::DequePushBack)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("DequePushBack ok");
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
