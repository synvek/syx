//! C-3fy MIR thick residual park-prep — four buckets inventoried; no new MIR codes; C-3cb 不插队.

use smol_str::SmolStr;
use syx_mir::MirOp;
use syx_stdlib::{host_fn_arity, host_fn_index, HostFnId};

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn read_rel(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// ADR + census must inventory four thick buckets and keep C-3cb 不插队 / park C-0e.
#[test]
fn c3fy_adr_and_census_four_buckets_ok() {
    let adr = read_rel("docs/adr/mir-hostfn-defid-park-prep.md");
    for needle in [
        "Full exception GA",
        "Callee / MirOp call-semantics GA",
        "CFG / emit path-sensitive",
        "φ / remap / local-type metadata",
        "Unlock checklist",
        "不插队",
        "park C-0e",
        "C-3 remains `[~]`",
        "no new MIR",
    ] {
        assert!(
            adr.contains(needle),
            "C-3fy ADR must contain: {needle}"
        );
    }

    let census = read_rel("plan/harness/census-docs/c-3fy-mir-thick-residual-park-prep-census.md");
    for needle in [
        "C-3fy",
        "Full exception",
        "Callee",
        "path-sensitive",
        "φ / remap",
        "park C-0e",
        "C-3",
        "[~]",
        "46/46",
        "不插队",
    ] {
        assert!(
            census.contains(needle),
            "C-3fy census must contain: {needle}"
        );
    }

    let fx = read_rel("docs/adr/mir-hostfn-defid-park-prep.md");
    assert!(
        fx.contains("c-3fy-mir-thick-residual-park-prep"),
        "C-3fx ADR must cross-link C-3fy"
    );
    let fw = read_rel("docs/adr/mir-hostfn-defid-park-prep.md");
    assert!(
        fw.contains("c-3fy-mir-thick-residual-park-prep"),
        "C-3fw ADR must cross-link C-3fy"
    );
}

/// Prior park-prep boundaries must remain: Call name-based; C-3fw deferred dual set still None.
#[test]
fn c3fy_prior_defid_dual_boundaries_still_hold() {
    let op = MirOp::Call(SmolStr::new("foo"));
    match op {
        MirOp::Call(name) => assert_eq!(name.as_str(), "foo"),
        other => panic!("expected name Call, got {other:?}"),
    }
    let mir_types = read_rel("crates/syx-mir/src/mir_types.rs");
    assert!(
        mir_types.contains("    Call(SmolStr),"),
        "Call should remain name/SmolStr-based"
    );
    assert!(
        !mir_types.contains("CallModule(")
            && !mir_types.contains("CallModuleId")
            && !mir_types.contains("    Call(ModuleId"),
        "Call(ModuleId) IR still parked"
    );

    // C-3fw/C-3fz deferred set must stay None (pilot honesty = 622/10).
    const DEFERRED: &[HostFnId] = &[
        HostFnId::ChannelSelect,
        HostFnId::ChannelSelectTimeout,
        HostFnId::ChannelSelectDefault,
        HostFnId::ChannelSelectMixedAwait,
        HostFnId::CodableEncode,
        HostFnId::CodableDecode,
        HostFnId::TaskDetach,
        HostFnId::ReflectSpecialization,
        HostFnId::FileWithOpenFail,
        HostFnId::RandomNextInt64,
    ];
    for &id in DEFERRED {
        assert_eq!(
            host_fn_arity(host_fn_index(id)),
            None,
            "{id:?} must remain deferred (C-3fw)"
        );
    }
}

/// No new MIR diagnostic code introduced by this park-prep window (honesty pin).
#[test]
fn c3fy_no_new_mir_code_claimed_in_adr() {
    let adr = read_rel("docs/adr/mir-hostfn-defid-park-prep.md");
    assert!(
        adr.contains("≠ new MIR diagnostic codes") || adr.contains("no new MIR"),
        "ADR must non-claim new MIR codes"
    );
    // Must not invent a fictional MIR09x for this window.
    assert!(
        !adr.contains("**MIR086**") && !adr.contains("**MIR087**"),
        "C-3fy must not introduce new MIR0xx codes"
    );
}
