//! HostFn dual/variable arity strategy park-prep — deferred remain None; dual CallHost abandons.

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

const DEFERRED: &[HostFnId] = &[
    HostFnId::ChannelSelect,
    HostFnId::ChannelSelectTimeout,
    HostFnId::ChannelSelectDefault,
    HostFnId::ChannelSelectMixedAwait,
    HostFnId::CodableEncode,
    HostFnId::CodableDecode,
    HostFnId::TaskDetach,
    HostFnId::ReflectSpecialization,
    HostFnId::FileWithOpenFail,
    HostFnId::RandomNextInt64, // VM 0|1-arg
];

#[test]
fn deferred_dual_variable_remain_none() {
    for &id in DEFERRED {
        assert_eq!(host_fn_arity(idx(id)), None, "{id:?} still deferred");
    }
}

#[test]
fn fixed_arity_pilot_exactly_622() {
    let n_some = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    let n_none = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_none())
        .count();
    // Honesty: 622 fixed + 10 deferred (incl. RandomNextInt64); total 632.
    assert_eq!(
        n_some, 622,
        "fixed-arity pilot size {n_some} != 622 at dual park-prep"
    );
    assert_eq!(
        n_none, 10,
        "deferred None count {n_none} != 10 at dual park-prep"
    );
    assert_eq!(HostFnId::all().len(), 632);
}

#[test]
fn dual_channel_select_callhost_abandons() {
    assert_eq!(host_fn_arity(idx(HostFnId::ChannelSelect)), None);
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![MirOp::CallHost(idx(HostFnId::ChannelSelect)), MirOp::Return],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("dual ChannelSelect abandons (≠ MIR081)");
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
