//! C-3fz HostFn arity pilot honesty repair — ledger 622/10; RandomNextInt64 deferred.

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

#[test]
fn c3fz_adr_census_keywords_ok() {
    let adr = read_rel("docs/adr/mir-hostfn-defid-park-prep.md");
    for needle in [
        "622",
        "10",
        "RandomNextInt64",
        "park C-0e",
        "Corrected ledger",
        "≠ dual",
    ] {
        assert!(
            adr.contains(needle),
            "C-3fz ADR must contain: {needle}"
        );
    }
    let census = read_rel("plan/harness/census-docs/c-3fz-hostfn-arity-pilot-honesty-repair-census.md");
    for needle in [
        "C-3fz",
        "622",
        "10",
        "RandomNextInt64",
        "park C-0e",
        "46/46",
    ] {
        assert!(
            census.contains(needle),
            "C-3fz census must contain: {needle}"
        );
    }
    let fw = read_rel("docs/adr/mir-hostfn-defid-park-prep.md");
    assert!(
        fw.contains("c-3fz-hostfn-arity-pilot-honesty-repair"),
        "C-3fw ADR must cross-link C-3fz"
    );
}

#[test]
fn c3fz_random_next_int64_deferred_and_pilot_622() {
    assert_eq!(
        host_fn_arity(host_fn_index(HostFnId::RandomNextInt64)),
        None,
        "RandomNextInt64 must stay deferred"
    );
    let n_some = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_some())
        .count();
    let n_none = HostFnId::all()
        .iter()
        .filter(|id| host_fn_arity(host_fn_index(**id)).is_none())
        .count();
    assert_eq!(n_some, 622);
    assert_eq!(n_none, 10);
    assert_eq!(HostFnId::all().len(), 632);
}
