//! HostFn arity pilot expand30 — MIR081 covers Codable rem + Orm thin + deferred (2,1)/(3,1).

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
fn expand30_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::CodableL14RegisterRename, 3, 1),
        (HostFnId::OrmSaveOn, 3, 1),
        (HostFnId::OrmFindWhere, 3, 1),
        (HostFnId::OrmDeleteWhere, 3, 1),
        (HostFnId::GuiTouchEvent, 3, 1),
        (HostFnId::SynuiSlider, 3, 1),
        (HostFnId::StrInstSubstring, 3, 1),
        (HostFnId::RegexReplaceAll, 3, 1),
        (HostFnId::ArraySetAt, 3, 1),
        (HostFnId::BytesSlice, 3, 1),
        (HostFnId::NetSetsockopt, 3, 1),
        (HostFnId::JsonStreamWrite, 3, 1),
        (HostFnId::CryptoEd25519Verify, 3, 1),
        (HostFnId::CryptoAesGcmEncrypt, 3, 1),
        (HostFnId::MetricsCounterIncLabels, 3, 1),
        (HostFnId::TestingAssertEq, 3, 1),
    ];
    for &(id, pop, push) in samples {
        assert_eq!(host_fn_arity(idx(id)), Some((pop, push)), "{id:?} arity");
    }
}

#[test]
fn expand30_pilot_count_at_least_516() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 516, "pilot size {n} < 516 after expand30");
}

#[test]
fn codable_l14_register_rename_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::CodableL14RegisterRename)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("CodableL14RegisterRename");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn orm_find_where_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::OrmFindWhere)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("OrmFindWhere");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn str_inst_substring_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::StrInstSubstring)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("StrInstSubstring");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn codable_l14_register_rename_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::CallHost(idx(HostFnId::CodableL14RegisterRename)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("CodableL14RegisterRename ok");
}

#[test]
fn orm_find_where_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::CallHost(idx(HostFnId::OrmFindWhere)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("OrmFindWhere ok");
}

#[test]
fn str_inst_substring_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::ConstI32(3),
                MirOp::CallHost(idx(HostFnId::StrInstSubstring)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("StrInstSubstring ok");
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
