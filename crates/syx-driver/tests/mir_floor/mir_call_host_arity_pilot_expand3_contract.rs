//! C-3cm: HostFn arity pilot expand3 — MIR081 covers Crypto/Url/Tcp/RegexFindAll/FmtFormat/FileClose.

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
fn expand3_table_samples_match_vm() {
    let samples: &[(HostFnId, u32, u32)] = &[
        (HostFnId::CryptoSha256, 1, 1),
        (HostFnId::CryptoSha512, 1, 1),
        (HostFnId::CryptoHmacSha256, 2, 1),
        (HostFnId::UrlParse, 1, 1),
        (HostFnId::UrlEncode, 1, 1),
        (HostFnId::UrlDecode, 1, 1),
        (HostFnId::UrlEncodeQuery, 1, 1),
        (HostFnId::TcpHandleRelease, 1, 1),
        (HostFnId::TcpConnect, 2, 1),
        (HostFnId::TcpRead, 2, 1),
        (HostFnId::TcpWrite, 2, 1),
        (HostFnId::TcpListen, 2, 1),
        (HostFnId::RegexFindAll, 2, 1),
        (HostFnId::FmtFormat, 2, 1),
        (HostFnId::FileClose, 1, 1),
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
fn expand3_pilot_count_at_least_76() {
    let n = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    assert!(n >= 76, "pilot size {n} < 76 after C-3cm expand3");
}

#[test]
fn crypto_sha256_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::CryptoSha256)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("CryptoSha256");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn url_parse_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::UrlParse)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("UrlParse");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn file_close_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![MirOp::CallHost(idx(HostFnId::FileClose)), MirOp::Return],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("FileClose");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn crypto_hmac_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::CryptoHmacSha256)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("CryptoHmacSha256");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn tcp_connect_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::TcpConnect)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("TcpConnect");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn regex_find_all_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::RegexFindAll)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("RegexFindAll");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn fmt_format_underflow_mir081() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "bad",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::FmtFormat)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    let err = verify_mir_call_host_arity_floor(&mir).expect_err("FmtFormat");
    assert_eq!(err.code.as_deref(), Some("MIR081"), "{err}");
}

#[test]
fn crypto_sha256_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::CallHost(idx(HostFnId::CryptoSha256)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("CryptoSha256 ok");
}

#[test]
fn tcp_connect_ok_height() {
    let mir = MirModule {
        functions: vec![flat_fn(
            "ok",
            vec![
                MirOp::ConstI32(1),
                MirOp::ConstI32(2),
                MirOp::CallHost(idx(HostFnId::TcpConnect)),
                MirOp::Return,
            ],
        )],
        ..Default::default()
    };
    verify_mir_call_host_arity_floor(&mir).expect("TcpConnect ok");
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
    assert_eq!(host_fn_arity(idx(HostFnId::HasherNew)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpServe)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpShutdown)), None);
    assert_eq!(host_fn_arity(idx(HostFnId::HttpRequestAsync)), None);
}
