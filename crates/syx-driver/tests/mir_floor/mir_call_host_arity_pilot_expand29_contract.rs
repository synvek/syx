//! HostFn arity pilot expand29 — MIR081 covers Gui Mobile/Pixel/Key + Codable L4/L14 + Gui (3,1).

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
fn expand29_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::GuiMobileEventPump, 1, 1),
        (HostFnId::GuiMobileRunLoopOnce, 1, 1),
        (HostFnId::GuiMobilePixelRead, 1, 1),
        (HostFnId::GuiPixelRead, 1, 1),
        (HostFnId::GuiMobileCanvasDraw, 2, 1),
        (HostFnId::GuiWinitCanvasDraw, 2, 1),
        (HostFnId::GuiKeyInject, 2, 1),
        (HostFnId::CodableEncodeL4, 2, 1),
        (HostFnId::CodableDecodeL4, 2, 1),
        (HostFnId::CodableSchemaRegister, 2, 1),
        (HostFnId::CodableL14RegisterMigration, 2, 1),
        (HostFnId::CodableEncodeL14, 2, 1),
        (HostFnId::CodableDecodeL14, 2, 1),
        (HostFnId::GuiOnClick, 3, 1),
        (HostFnId::GuiLayoutConfigure, 3, 1),
        (HostFnId::GuiWidgetSetText, 3, 1),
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
fn expand29_pilot_count_at_least_500() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 500, "pilot size {n} < 500 after expand29");
}

#[test]
fn gui_mobile_event_pump_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::CallHost(idx(HostFnId::GuiMobileEventPump)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiMobileEventPump");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_pixel_read_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::GuiPixelRead)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiPixelRead");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_key_inject_single_value_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiKeyInject)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("GuiKeyInject");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn gui_mobile_event_pump_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiMobileEventPump)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiMobileEventPump ok");
}

#[test]
fn gui_pixel_read_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::GuiPixelRead)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiPixelRead ok");
}

#[test]
fn gui_key_inject_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::GuiKeyInject)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("GuiKeyInject ok");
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
