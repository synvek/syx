//! C-8g feedback thick residual park-prep — four buckets inventoried; no formatter/parser change; C-8 [~].

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn read_rel(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// ADR + census must inventory four feedback residual buckets and keep park C-0e / C-8 [~].
#[test]
fn c8g_adr_and_census_four_buckets_ok() {
    let adr = read_rel("docs/adr/feedback-thick-residual-park-prep.md");
    for needle in [
        "Format / CST lossless GA",
        "True CallSuper / Ch15 厚初始化语义 GA",
        "Parser legacy_accept 移除 GA",
        "CST postfix 深刀 / codegen Break GA",
        "Unlock checklist",
        "park C-0e",
        "C-8 remains `[~]`",
        "no formatter / parser accept / CallSuper behavior change",
        "C-8a…C-8f",
    ] {
        assert!(adr.contains(needle), "C-8g ADR must contain: {needle}");
    }

    let census =
        read_rel("plan/harness/census-docs/c-8g-feedback-thick-residual-park-prep-census.md");
    for needle in [
        "C-8g",
        "lossless",
        "CallSuper",
        "legacy",
        "postfix",
        "park C-0e",
        "C-8",
        "[~]",
        "46/46",
        "Unlock",
    ] {
        assert!(
            census.contains(needle),
            "C-8g census must contain: {needle}"
        );
    }
}

/// Matrix C-8f Soft park + C-8g cross-link; UsageGuide C-8f Honesty ≠ lossless must remain.
#[test]
fn c8g_matrix_and_c8f_honesty_still_hold() {
    let matrix = read_rel("docs/gates/backend-ci-matrix.md");
    for needle in [
        "### C-8f",
        "Soft park",
        "CST lossless",
        "CallSuper",
        "remove parser legacy",
        "### C-8g",
        "c-8g-feedback-thick-residual-park-prep",
        "C-8 remains `[~]`",
    ] {
        assert!(
            matrix.contains(needle),
            "matrix C-8f Soft park / C-8g must contain: {needle}"
        );
    }

    let en = read_rel("docs/9_UsageGuide.md");
    assert!(
        en.contains("Honesty (C-8f)") && en.contains("lossless GA"),
        "UsageGuide en C-8f Honesty ≠ lossless GA must remain"
    );
    let zh = read_rel("docs/zh/9_UsageGuide.zh-CN.md");
    assert!(
        zh.contains("诚实（C-8f）") && zh.contains("lossless GA"),
        "UsageGuide zh C-8f Honesty ≠ lossless GA must remain"
    );

    let c8f = read_rel("plan/harness/census-docs/c-8f-cst-residual-note-census.md");
    for needle in ["C-8g", "lossless GA", "CallSuper", "parser legacy"] {
        assert!(
            c8f.contains(needle),
            "C-8f census must retain / cross-link: {needle}"
        );
    }
}
