//! HostFn arity pilot expand11 — MIR081 covers MathFloat32 close + Simd core lane slice1.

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
fn expand11_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::MathFloat32Remainder, 2, 1),
        (HostFnId::MathFloat32NextUp, 1, 1),
        (HostFnId::MathFloat32NextDown, 1, 1),
        (HostFnId::SimdReduceAdd, 1, 1),
        (HostFnId::SimdNot, 1, 1),
        (HostFnId::SimdAnd, 2, 1),
        (HostFnId::SimdOr, 2, 1),
        (HostFnId::SimdXor, 2, 1),
        (HostFnId::SimdMin, 2, 1),
        (HostFnId::SimdMax, 2, 1),
        (HostFnId::SimdShl, 2, 1),
        (HostFnId::SimdShr, 2, 1),
        (HostFnId::SimdF32Add, 2, 1),
        (HostFnId::SimdF32Sub, 2, 1),
        (HostFnId::SimdF32Mul, 2, 1),
        (HostFnId::SimdF32Div, 2, 1),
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
fn expand11_pilot_count_at_least_212() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 212, "pilot size {n} < 212 after expand11");
}

#[test]
fn math_float32_next_up_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::MathFloat32NextUp)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloat32NextUp");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_not_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SimdNot)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdNot");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_remainder_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32Remainder)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloat32Remainder");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_and_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdAnd)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdAnd");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_next_up_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32NextUp)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32NextUp ok");
}

#[test]
fn simd_not_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdNot)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdNot ok");
}

#[test]
fn math_float32_remainder_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::MathFloat32Remainder)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32Remainder ok");
}

#[test]
fn simd_and_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SimdAnd)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdAnd ok");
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
