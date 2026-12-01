//! HostFn arity pilot expand28 — MIR081 covers Synui Bind rem + Tab/Nav + Gui Canvas/Mobile thin.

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
fn expand28_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::SynuiBindSlider, 2, 1),
        (HostFnId::SynuiBindProgress, 2, 1),
        (HostFnId::SynuiBindPicker, 2, 1),
        (HostFnId::SynuiBindTextArea, 2, 1),
        (HostFnId::SynuiBindList, 2, 1),
        (HostFnId::SynuiBindImage, 2, 1),
        (HostFnId::SynuiBindScrollView, 2, 1),
        (HostFnId::SynuiBindTabView, 2, 1),
        (HostFnId::SynuiBindNavigation, 2, 1),
        (HostFnId::SynuiTabView, 2, 1),
        (HostFnId::SynuiNavigation, 2, 1),
        (HostFnId::GuiWinitEventPump, 1, 1),
        (HostFnId::GuiMobileWindowCreate, 1, 1),
        (HostFnId::GuiCanvasDraw, 2, 1),
        (HostFnId::GuiWidgetGetText, 2, 1),
        (HostFnId::GuiClickInject, 2, 1),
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
fn expand28_pilot_count_at_least_484() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 484, "pilot size {n} < 484 after expand28");
}

#[test]
fn gui_winit_event_pump_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::GuiWinitEventPump)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiWinitEventPump");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_mobile_window_create_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::GuiMobileWindowCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiMobileWindowCreate");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn synui_bind_progress_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::SynuiBindProgress)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("SynuiBindProgress");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_winit_event_pump_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiWinitEventPump)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiWinitEventPump ok");
}

#[test]
fn gui_mobile_window_create_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiMobileWindowCreate)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiMobileWindowCreate ok");
}

#[test]
fn synui_bind_progress_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::SynuiBindProgress)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("SynuiBindProgress ok");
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
