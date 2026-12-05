//! C-0z cross-axis thick-unlock convergence ledger — meta four buckets; index nine ADRs; park C-0e.

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn read_rel(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn assert_file(rel: &str) {
    let p = repo_root().join(rel);
    assert!(p.is_file(), "missing indexed artifact: {rel}");
}

/// ADR + census must inventory meta four buckets and keep park C-0e.
#[test]
fn c0z_adr_and_census_meta_buckets_ok() {
    let adr = read_rel("docs/adr/cross-axis-thick-unlock-ledger.md");
    for needle in [
        "语义厚 unlock",
        "MIR 厚 unlock",
        "`[~]` 运营轴厚 unlock",
        "`[x]` 轴仍 park 厚 GA",
        "Cross-axis Unlock checklist",
        "park C-0e",
        "C-0e remains `[-]`",
        "no `type_checker` / CI / formatter / fuzz behavior change",
        "C-0e-2",
        "C-0v8g",
        "C-3fy",
        "C-5i",
        "C-7d",
        "C-8g",
        "C-1e",
        "C-2e",
        "C-4f",
    ] {
        assert!(adr.contains(needle), "C-0z ADR must contain: {needle}");
    }

    let census = read_rel(
        "plan/harness/census-docs/c-0z-cross-axis-thick-unlock-convergence-ledger-census.md",
    );
    for needle in [
        "C-0z",
        "语义",
        "MIR",
        "运营轴",
        "park C-0e",
        "[-]",
        "46/46",
        "Unlock",
        "nine",
    ] {
        assert!(
            census.contains(needle),
            "C-0z census must contain: {needle}"
        );
    }
}

/// Nine thick park-prep ADRs must remain on disk (ledger index integrity).
#[test]
fn c0z_nine_thick_adrs_indexed_ok() {
    for rel in [
        "docs/adr/integer-narrowing-literal-static-boundary.md",
        "docs/adr/host-methodid-park-prep.md",
        "docs/adr/managed-heap-thick-residual-park-prep.md",
        "docs/adr/backend-residual-park-prep.md",
        "docs/adr/mir-hostfn-defid-park-prep.md",
        "docs/adr/manifest-lock-thick-residual-park-prep.md",
        "docs/adr/macro-embed-thick-residual-park-prep.md",
        "docs/adr/test-signal-thick-residual-park-prep.md",
        "docs/adr/feedback-thick-residual-park-prep.md",
    ] {
        assert_file(rel);
        let body = read_rel(rel);
        assert!(
            body.contains("park C-0e"),
            "{rel} must retain park C-0e narrative"
        );
        assert!(
            body.contains("Unlock checklist"),
            "{rel} must retain Unlock checklist"
        );
    }

    let matrix = read_rel("docs/gates/backend-ci-matrix.md");
    for needle in [
        "### C-0z",
        "c-0z-cross-axis-thick-unlock-convergence-ledger",
        "park C-0e",
    ] {
        assert!(
            matrix.contains(needle),
            "matrix must contain C-0z: {needle}"
        );
    }
}
