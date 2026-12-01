//! HostFn arity pilot expand27 — MIR081 covers Synui Bind/Checkbox rem + Gui Button/Winit thin.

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
fn expand27_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SynuiSignalNumberNew, 1, 1),
        (HostFnId::SynuiSignalNumberGet, 1, 1),
        (HostFnId::SynuiCheckbox, 2, 1),
        (HostFnId::SynuiRadio, 2, 1),
        (HostFnId::SynuiPicker, 2, 1),
        (HostFnId::SynuiSpacer, 2, 1),
        (HostFnId::SynuiSignalNumberSet, 2, 1),
        (HostFnId::SynuiSignalBoolSet, 2, 1),
        (HostFnId::SynuiBindTextField, 2, 1),
        (HostFnId::SynuiBindCheckbox, 2, 1),
        (HostFnId::SynuiBindSwitch, 2, 1),
        (HostFnId::SynuiBindRadio, 2, 1),
        (HostFnId::GuiWinitWindowCreate, 1, 1),
        (HostFnId::GuiButtonCreate, 2, 1),
        (HostFnId::GuiTextFieldCreate, 2, 1),
        (HostFnId::GuiLayoutCreate, 2, 1),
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
fn expand27_pilot_count_at_least_468() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 468, "pilot size {n} < 468 after expand27");
}

#[test]
fn synui_signal_number_new_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::SynuiSignalNumberNew)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SynuiSignalNumberNew");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_winit_window_create_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::GuiWinitWindowCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiWinitWindowCreate");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn synui_bind_checkbox_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SynuiBindCheckbox)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SynuiBindCheckbox");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn synui_signal_number_new_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SynuiSignalNumberNew)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SynuiSignalNumberNew ok");
}

#[test]
fn gui_winit_window_create_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiWinitWindowCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiWinitWindowCreate ok");
}

#[test]
fn synui_bind_checkbox_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SynuiBindCheckbox)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SynuiBindCheckbox ok");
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
