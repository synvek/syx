//! HostFn arity pilot expand25 — MIR081 covers Sql Exec/Query/Bind + Synui Signal/Label/Button thin.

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
fn expand25_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SqlExec, 1, 1),
        (HostFnId::SqlQuery, 1, 1),
        (HostFnId::SqlExecOn, 2, 1),
        (HostFnId::SqlQueryOn, 2, 1),
        (HostFnId::SqlPrepareOn, 2, 1),
        (HostFnId::SqlMigrate, 1, 1),
        (HostFnId::SqlBindStep, 2, 1),
        (HostFnId::SqlBindMulti, 1, 1),
        (HostFnId::SynuiSignalNew, 1, 1),
        (HostFnId::SynuiSignalGet, 1, 1),
        (HostFnId::SynuiSignalSet, 2, 1),
        (HostFnId::SynuiSignalBoolGet, 1, 1),
        (HostFnId::SynuiLabel, 1, 1),
        (HostFnId::SynuiButton, 1, 1),
        (HostFnId::SynuiButtonOnClick, 2, 1),
        (HostFnId::SynuiButtonClick, 1, 1),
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
fn expand25_pilot_count_at_least_436() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 436, "pilot size {n} < 436 after expand25");
}

#[test]
fn sql_exec_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SqlExec)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SqlExec");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn synui_label_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SynuiLabel)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SynuiLabel");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn sql_exec_on_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SqlExecOn)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SqlExecOn");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn synui_signal_set_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SynuiSignalSet)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SynuiSignalSet");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn sql_exec_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SqlExec)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SqlExec ok");
}

#[test]
fn synui_label_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SynuiLabel)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SynuiLabel ok");
}

#[test]
fn sql_exec_on_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SqlExecOn)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SqlExecOn ok");
}

#[test]
fn synui_signal_set_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SynuiSignalSet)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SynuiSignalSet ok");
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
