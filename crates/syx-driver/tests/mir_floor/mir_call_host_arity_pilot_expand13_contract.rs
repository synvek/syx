//! HostFn arity pilot expand13 — MIR081 covers Simd rematch slice3 (I8 minmax/compare + sat).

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
fn expand13_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SimdI8Min, 2, 1),
        (HostFnId::SimdI8Max, 2, 1),
        (HostFnId::SimdI8UMin, 2, 1),
        (HostFnId::SimdI8UMax, 2, 1),
        (HostFnId::SimdI8Abs, 1, 1),
        (HostFnId::SimdI8Neg, 1, 1),
        (HostFnId::SimdI8Eq, 2, 1),
        (HostFnId::SimdI8Ne, 2, 1),
        (HostFnId::SimdI8Lt, 2, 1),
        (HostFnId::SimdI8Gt, 2, 1),
        (HostFnId::SimdI8Le, 2, 1),
        (HostFnId::SimdI8Ge, 2, 1),
        (HostFnId::SimdI64Add, 2, 1),
        (HostFnId::SimdI8AddSat, 2, 1),
        (HostFnId::SimdI8SubSat, 2, 1),
        (HostFnId::SimdI8AvgrU, 2, 1),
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
fn expand13_pilot_count_at_least_244() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 244, "pilot size {n} < 244 after expand13");
}

#[test]
fn simd_i8_abs_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SimdI8Abs)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdI8Abs");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_i8_min_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdI8Min)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdI8Min");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_i8_eq_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdI8Eq)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdI8Eq");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_i8_abs_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdI8Abs)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdI8Abs ok");
}

#[test]
fn simd_i8_min_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SimdI8Min)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdI8Min ok");
}

#[test]
fn simd_i8_eq_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SimdI8Eq)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdI8Eq ok");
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
