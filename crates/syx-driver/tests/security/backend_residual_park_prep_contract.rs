//! C-2e Backend residual park-prep — four buckets inventoried; no CI/capability native= change; C-2 [x].

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn read_rel(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// ADR + census must inventory four backend residual buckets and keep park C-0e / C-2 [x].
#[test]
fn c2e_adr_and_census_four_buckets_ok() {
    let adr = read_rel("docs/adr/backend-residual-park-prep.md");
    for needle in [
        "net.tls.server` paid `native=real` raise",
        "macOS required full-native",
        "Capability / matrix honesty tension",
        "R-50 / daemon GA residual",
        "Unlock checklist",
        "park C-0e",
        "C-2 remains `[x]`",
        "no CI job / capability `native=` behavior change",
        "C-2a…C-2d",
    ] {
        assert!(adr.contains(needle), "C-2e ADR must contain: {needle}");
    }

    let census = read_rel("plan/harness/census-docs/c-2e-backend-residual-park-prep-census.md");
    for needle in [
        "C-2e",
        "tls.server",
        "macOS",
        "honesty",
        "R-50",
        "park C-0e",
        "C-2",
        "[x]",
        "46/46",
        "Unlock",
    ] {
        assert!(
            census.contains(needle),
            "C-2e census must contain: {needle}"
        );
    }
}

/// Matrix Still park keywords + C-2e cross-link must remain (honesty pin).
#[test]
fn c2e_matrix_still_park_keywords_ok() {
    let matrix = read_rel("docs/gates/backend-ci-matrix.md");
    for needle in [
        "### Still park (post C-2)",
        "net.tls.server",
        "paid raise",
        "macOS required full-native",
        "R-50",
        "c-2e-backend-residual-park-prep",
        "### C-2e",
    ] {
        assert!(
            matrix.contains(needle),
            "matrix Still park / C-2e must contain: {needle}"
        );
    }
}

/// Product `native=real` count narrative stays 16; tls.server stays unpaid partial.
#[test]
fn c2e_native_real_floor_and_tls_server_partial_ok() {
    let caps = read_rel("packages/internal/capabilities.toml");
    // backends = { … native = "real" … } — product floor narrative stays 16.
    let native_real = caps.matches("native = \"real\"").count();
    assert_eq!(
        native_real, 16,
        "product native=real floor must remain 16 (got {native_real})"
    );

    let idx = caps
        .find("id = \"net.tls.server\"")
        .expect("net.tls.server row");
    let slice = &caps[idx..idx + 400.min(caps.len() - idx)];
    assert!(
        slice.contains("native = \"partial\""),
        "net.tls.server must remain native=partial (≠ paid raise): {slice}"
    );
    assert!(
        slice.contains("status = \"implemented\""),
        "net.tls.server status=implemented honesty tension retained: {slice}"
    );

    let ci = read_rel(".github/workflows/ci.yml");
    // macOS job stays soft; full-native-linux stays required (no continue-on-error on that job header region).
    let macos = ci
        .find("native-macos:")
        .expect("native-macos job");
    let macos_slice = &ci[macos..macos + 200.min(ci.len() - macos)];
    assert!(
        macos_slice.contains("continue-on-error: true"),
        "native-macos must remain soft: {macos_slice}"
    );
    assert!(
        ci.contains("full-native-linux:"),
        "full-native-linux job must remain"
    );
}
