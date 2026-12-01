//! HostFn arity pilot expand12 — MIR081 covers Simd typed rematch slice2 (F64/I16/I8).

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
fn expand12_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SimdF64Add, 2, 1),
        (HostFnId::SimdF64Sub, 2, 1),
        (HostFnId::SimdF64Mul, 2, 1),
        (HostFnId::SimdF64Div, 2, 1),
        (HostFnId::SimdI16Add, 2, 1),
        (HostFnId::SimdI16Sub, 2, 1),
        (HostFnId::SimdI16Mul, 2, 1),
        (HostFnId::SimdI8Add, 2, 1),
        (HostFnId::SimdI8Sub, 2, 1),
        (HostFnId::SimdI8Mul, 2, 1),
        (HostFnId::SimdI8And, 2, 1),
        (HostFnId::SimdI8Or, 2, 1),
        (HostFnId::SimdI8Xor, 2, 1),
        (HostFnId::SimdI8Not, 1, 1),
        (HostFnId::SimdI8Shl, 2, 1),
        (HostFnId::SimdI8Shr, 2, 1),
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
fn expand12_pilot_count_at_least_228() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 228, "pilot size {n} < 228 after expand12");
}

#[test]
fn simd_i8_not_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SimdI8Not)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdI8Not");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_f64_add_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdF64Add)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdF64Add");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_i16_add_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdI16Add)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SimdI16Add");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn simd_i8_not_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SimdI8Not)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdI8Not ok");
}

#[test]
fn simd_f64_add_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SimdF64Add)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdF64Add ok");
}

#[test]
fn simd_i16_add_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SimdI16Add)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SimdI16Add ok");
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
