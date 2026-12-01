//! HostFn arity pilot expand26 — MIR081 covers Synui layout/widgets + Gui retired thin.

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
fn expand26_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SynuiColumn, 1, 1),
        (HostFnId::SynuiRow, 1, 1),
        (HostFnId::SynuiTextField, 1, 1),
        (HostFnId::SynuiSwitch, 1, 1),
        (HostFnId::SynuiProgress, 1, 1),
        (HostFnId::SynuiTextArea, 1, 1),
        (HostFnId::SynuiList, 1, 1),
        (HostFnId::SynuiImage, 1, 1),
        (HostFnId::SynuiScrollView, 1, 1),
        (HostFnId::SynuiDivider, 1, 1),
        (HostFnId::SynuiStack, 1, 1),
        (HostFnId::SynuiSignalBoolNew, 1, 1),
        (HostFnId::GuiWindowCreate, 1, 1),
        (HostFnId::GuiEventPump, 1, 1),
        (HostFnId::GuiRunLoopOnce, 1, 1),
        (HostFnId::GuiLabelCreate, 2, 1),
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
fn expand26_pilot_count_at_least_452() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 452, "pilot size {n} < 452 after expand26");
}

#[test]
fn synui_column_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::SynuiColumn)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SynuiColumn");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_window_create_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::GuiWindowCreate)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiWindowCreate");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_label_create_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiLabelCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiLabelCreate");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn synui_column_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SynuiColumn)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SynuiColumn ok");
}

#[test]
fn gui_window_create_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiWindowCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiWindowCreate ok");
}

#[test]
fn gui_label_create_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::GuiLabelCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiLabelCreate ok");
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
