//! C-5i macro/embed thick residual park-prep — four buckets inventoried; no runtime change; C-5h nails hold.

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn read_rel(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// ADR + census must inventory four thick buckets and keep park C-0e / C-5 [~].
#[test]
fn c5i_adr_and_census_four_buckets_ok() {
    let adr = read_rel("docs/adr/macro-embed-thick-residual-park-prep.md");
    for needle in [
        "Full syscall / seccomp GA",
        "True OS sandbox GA",
        "WASI / wasm guest capability GA",
        "Cgroup / true heap / cross-platform resource hard wall",
        "Unlock checklist",
        "park C-0e",
        "C-5 remains `[~]`",
        "no runtime behavior change",
        "C-5a…C-5h",
    ] {
        assert!(adr.contains(needle), "C-5i ADR must contain: {needle}");
    }

    let census =
        read_rel("plan/harness/census-docs/c-5i-macro-embed-thick-residual-park-prep-census.md");
    for needle in [
        "C-5i",
        "Full syscall",
        "OS sandbox",
        "WASI",
        "Cgroup",
        "park C-0e",
        "C-5",
        "[~]",
        "46/46",
        "Unlock",
    ] {
        assert!(
            census.contains(needle),
            "C-5i census must contain: {needle}"
        );
    }

    let threat = read_rel("docs/adr/macro-embed-threat-model.md");
    assert!(
        threat.contains("c-5i-macro-embed-thick-residual-park-prep"),
        "threat-model must cross-link C-5i"
    );
}

/// Threat-model Non-claims keywords must remain (honesty pin; C-5i does not erase them).
#[test]
fn c5i_threat_model_non_claims_still_hold() {
    let threat = read_rel("docs/adr/macro-embed-threat-model.md");
    for needle in [
        "## Non-claims",
        "full seccomp allowlist GA",
        "App Sandbox GA",
        "WASI",
        "cgroup",
        "OS sandbox from permission-sandbox alone",
        "C-5 `[x]`",
        "true guest heap metering",
        "macOS RSS hard wall",
    ] {
        assert!(
            threat.contains(needle),
            "threat-model Non-claims must still contain: {needle}"
        );
    }
}

/// Prior C-5h nails must remain registered (no reopen / no default-off regression at source level).
#[test]
fn c5i_c5h_nails_still_registered() {
    let grants = read_rel("crates/syx-driver/tests/security/permission_grants.rs");
    assert!(
        grants.contains("c5h_permission_sandbox_opt_out_allows_tcp"),
        "c5h opt-out nail must remain"
    );
    let fs = read_rel("crates/syx-driver/tests/security/permission_fs.rs");
    assert!(
        fs.contains("c5h_permission_default_on_fs_s024"),
        "c5h fs S024 nail must remain"
    );
    let smoke = read_rel("crates/syx-driver/tests/evergreen/smoke.rs");
    assert!(
        smoke.contains("c5h_permission_sandbox_default_on_and_opt_out"),
        "evergreen c5h nail must remain"
    );

    let adr = read_rel("docs/adr/macro-embed-thick-residual-park-prep.md");
    assert!(
        adr.contains("≠ runtime change") || adr.contains("no runtime behavior change"),
        "ADR must non-claim runtime change"
    );
    assert!(
        !adr.contains("default-off") || adr.contains("≠ C-5h default-off"),
        "C-5i must not flip C-5h to default-off"
    );
}
