//! C-7d test-signal thick residual park-prep — four buckets inventoried; no CI/count-gate/fuzz change; C-7 [~].

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn read_rel(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// ADR + census must inventory four test-signal residual buckets and keep park C-0e / C-7 [~].
#[test]
fn c7d_adr_and_census_four_buckets_ok() {
    let adr = read_rel("docs/adr/test-signal-thick-residual-park-prep.md");
    for needle in [
        "Farm/CDN scaffold 外移 stable GA",
        "多 fuzz target / benchmark 真信号扩面 GA",
        "soft CI job → required 晋升 GA",
        "巨型模块拆分 / 行为测矩阵 shard GA",
        "Unlock checklist",
        "park C-0e",
        "C-7 remains `[~]`",
        "no CI soft→required / count-gate floor / fuzz-target expansion",
        "C-7a…C-7c",
    ] {
        assert!(adr.contains(needle), "C-7d ADR must contain: {needle}");
    }

    let census =
        read_rel("plan/harness/census-docs/c-7d-test-signal-thick-residual-park-prep-census.md");
    for needle in [
        "C-7d",
        "Farm",
        "fuzz",
        "soft",
        "shard",
        "park C-0e",
        "C-7",
        "[~]",
        "46/46",
        "Unlock",
    ] {
        assert!(
            census.contains(needle),
            "C-7d census must contain: {needle}"
        );
    }
}

/// C-7c 3600/1700 + soft jobs + fuzz-smoke -runs=1 + matrix C-7d cross-link must remain.
#[test]
fn c7d_c7c_boundaries_and_matrix_ok() {
    let audit = read_rel("scripts/audit_behavioral_tests.sh");
    assert!(
        audit.contains("MIN_DRIVER=3600") && audit.contains("MIN_LSP=1700"),
        "count-gate SSOT must remain 3600/1700"
    );

    let ci = read_rel(".github/workflows/ci.yml");
    assert!(
        ci.contains("fuzz-smoke:") && ci.contains("-runs=1"),
        "fuzz-smoke -runs=1 must remain"
    );
    assert!(
        ci.contains("continue-on-error: true"),
        "soft jobs must remain continue-on-error"
    );
    // P1-5: PR soft job quota ≤5 (nested step soft uses deeper indent; not counted).
    let job_soft = ci
        .lines()
        .filter(|l| {
            let indent = l.len() - l.trim_start().len();
            indent == 4 && l.trim_start().starts_with("continue-on-error:")
        })
        .count();
    assert!(
        job_soft <= 5,
        "P1-5: job-level continue-on-error must be ≤5, got {job_soft}"
    );
    let reg = read_rel("docs/gates/ci-soft-fail-registry.md");
    assert!(
        reg.contains("P1-5") && reg.contains("job soft ≤5"),
        "ci-soft-fail-registry must document P1-5 quota"
    );
    assert!(
        ci.contains("--min-driver 3600 --min-lsp 1700"),
        "CI lint must retain 3600/1700"
    );

    let matrix = read_rel("docs/gates/backend-ci-matrix.md");
    for needle in [
        "### C-7c",
        "3600 / 1700",
        "C-7c+ park",
        "### C-7d",
        "c-7d-test-signal-thick-residual-park-prep",
        "C-7 remains `[~]`",
    ] {
        assert!(
            matrix.contains(needle),
            "matrix C-7c/C-7d must contain: {needle}"
        );
    }

    let c7c = read_rel("plan/harness/census-docs/c-7c-count-gate-census.md");
    for needle in ["C-7d", "C-7c+", "soft→required", "3600"] {
        assert!(
            c7c.contains(needle),
            "C-7c census must retain / cross-link: {needle}"
        );
    }
}
