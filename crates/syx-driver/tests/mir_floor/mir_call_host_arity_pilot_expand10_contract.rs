//! HostFn arity pilot expand10 — MIR081 covers MathFloat32 rematch slice3 + Fmod/Copysign.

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
fn expand10_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::MathFloat32Cosh, 1, 1),
        (HostFnId::MathFloat32Tanh, 1, 1),
        (HostFnId::MathFloat32Expm1, 1, 1),
        (HostFnId::MathFloat32Log1p, 1, 1),
        (HostFnId::MathFloat32Asinh, 1, 1),
        (HostFnId::MathFloat32Acosh, 1, 1),
        (HostFnId::MathFloat32Atanh, 1, 1),
        (HostFnId::MathFloat32Erf, 1, 1),
        (HostFnId::MathFloat32Erfc, 1, 1),
        (HostFnId::MathFloat32Tgamma, 1, 1),
        (HostFnId::MathFloat32Lgamma, 1, 1),
        (HostFnId::MathFloat32IsNan, 1, 1),
        (HostFnId::MathFloat32IsInfinite, 1, 1),
        (HostFnId::MathFloat32IsFinite, 1, 1),
        (HostFnId::MathFloat32Fmod, 2, 1),
        (HostFnId::MathFloat32Copysign, 2, 1),
    ];
    for &(id, pop, push) in samples {
        assert_eq!(host_fn_arity(idx(id)), Some((pop, push)), "{id:?} arity");
    }
}

#[test]
fn expand10_pilot_count_at_least_196() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 196, "pilot size {n} < 196 after expand10");
}

#[test]
fn math_float32_cosh_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::MathFloat32Cosh)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloat32Cosh");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_isnan_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::MathFloat32IsNan)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloat32IsNan");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_fmod_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32Fmod)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("MathFloat32Fmod");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn math_float32_cosh_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32Cosh)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32Cosh ok");
}

#[test]
fn math_float32_isnan_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::MathFloat32IsNan)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32IsNan ok");
}

#[test]
fn math_float32_fmod_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::MathFloat32Fmod)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("MathFloat32Fmod ok");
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
