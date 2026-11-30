//! HostFn arity pilot expand5 — MIR081 covers Str*/DateTime*/Random (pop≥1).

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
fn expand5_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::StrInstTrim, 1, 1),
        (HostFnId::StrInstLowercased, 1, 1),
        (HostFnId::StrInstUppercased, 1, 1),
        (HostFnId::StrInstLength, 1, 1),
        (HostFnId::StrUnicodeScalarCount, 1, 1),
        (HostFnId::StrUnicodeScalars, 1, 1),
        (HostFnId::StrUtf8Count, 1, 1),
        (HostFnId::StrUtf8Bytes, 1, 1),
        (HostFnId::StrNormalizedNFC, 1, 1),
        (HostFnId::StrNormalizedNFD, 1, 1),
        (HostFnId::StrCaseFolded, 1, 1),
        (HostFnId::StrInstHasPrefix, 2, 1),
        (HostFnId::StrInstSplit, 2, 1),
        (HostFnId::StrInstMatches, 2, 1),
        (HostFnId::DateTimeParse, 1, 1),
        (HostFnId::DateTimeParseIso8601, 1, 1),
        (HostFnId::DateTimeFormat, 2, 1),
        (HostFnId::DateTimeTimezoneOffset, 2, 1),
        (HostFnId::RandomNextInt64, 1, 1),
        (HostFnId::RandomFillBytes, 1, 1),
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
fn expand5_pilot_count_at_least_109() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 109, "pilot size {n} < 109 after expand5");
}

#[test]
fn str_inst_length_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::StrInstLength)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("StrInstLength");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn datetime_parse_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::DateTimeParse)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("DateTimeParse");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn random_fill_bytes_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::RandomFillBytes)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("RandomFillBytes");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn str_inst_split_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::StrInstSplit)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("StrInstSplit");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn str_inst_length_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::StrInstLength)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("StrInstLength ok");
}

#[test]
fn str_inst_split_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::StrInstSplit)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("StrInstSplit ok");
}

#[test]
fn datetime_format_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::DateTimeFormat)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("DateTimeFormat ok");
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
    assert_eq!(host_fn_arity(idx(HostFnId::DateTimeNow)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::RandomNextUInt64)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::DateTimeFormatWithTimezone)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::UrlBuild)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HasherNew)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpServe)), None);
}
