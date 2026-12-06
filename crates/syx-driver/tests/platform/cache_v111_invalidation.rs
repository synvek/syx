//! Driver cache v111 invalidation contract (full fingerprint cluster).
//! P1-3c: digests live in syx-cache-fingerprint; driver keeps wiring + lang_surface re-export.

#[test]
fn cache_v111_tag_active() {
    let lib = include_str!("../../src/lib.rs");
    let fp = include_str!("../../../syx-cache-fingerprint/src/lib.rs");
    assert!(fp.contains("syx-cache-v1"));
    assert!(!fp.contains("\"syx-cache-v110:"));
    assert!(
        lib.contains("mod cache_fingerprint;") || lib.contains("syx_cache_fingerprint"),
        "driver must keep fingerprint wiring"
    );
    assert!(fp.contains("cache_invalidation_tip_digest"));
}

#[test]
fn cache_v111_lang_surface_fingerprints() {
    let lib = include_str!("../../src/lib.rs");
    let surf = include_str!("../../../syx-cache-fingerprint/src/lang_surface_v1.rs");
    assert!(
        lib.contains("lang_surface_v1"),
        "driver must re-export lang_surface_v1"
    );
    assert!(surf.contains("lang-string-v1:multiline-literal-mvp"));
    assert!(surf.contains("lang-tuple-v1:product-type-mvp"));
    assert!(surf.contains("lang-nested-v1:qualified-path-mvp"));
    assert!(surf.contains("lang-range-v1:closed-range-mvp"));
    assert!(surf.contains("lang-character-v1:distinct-scalar-mvp"));
    assert!(surf.contains("lang-call-v1:external-label-mvp"));
    assert!(surf.contains("lang-call-v1:omit-underscore-mvp"));
    assert!(surf.contains("lang-call-v1:labeled-args-required"));
    assert!(surf.contains("lang-final-v1:sealed-removed-docs"));
}

#[test]
fn cache_v111_lang_surface_module() {
    let surf = include_str!("../../../syx-cache-fingerprint/src/lang_surface_v1.rs");
    assert!(surf.contains("lang-string-v1:docs-honesty"));
    assert!(surf.contains("lang-tuple-v1:named-elements-mvp"));
    assert!(surf.contains("lang-final-v1:final-only-honesty"));
}

#[test]
fn cache_v111_wasm_fingerprints() {
    let fp = include_str!("../../../syx-cache-fingerprint/src/lib.rs");
    assert!(fp.contains("wasm-simd16-guest-v22:all-any-true-mvp"));
}

#[test]
fn cache_v111_synui_deferred_farm_dist_frozen() {
    let fp = include_str!("../../../syx-cache-fingerprint/src/lib.rs");
    assert!(fp.contains("gui-synui-v12:deferred-no-v13"));
    assert!(!fp.contains("gui-synui-v13:"));
    assert!(fp.contains("farm-dist-v19:frozen-no-v20"));
    assert!(!fp.contains("farm-lease-token-v20:"));
    assert!(!fp.contains("dist-cdn-bgp-v20:"));
}

#[test]
fn cache_v111_inherit_fingerprints() {
    let fp = include_str!("../../../syx-cache-fingerprint/src/lib.rs");
    assert!(fp.contains("lang-props-v6:static-observers-mvp"));
    assert!(fp.contains("wasm-simd16-guest-v21:bitmask-mvp"));
}

#[test]
fn cache_v111_dx_fingerprints() {
    let fp = include_str!("../../../syx-cache-fingerprint/src/lib.rs");
    assert!(fp.contains("audit-align-v1:ci-script-adr-2600-3050"));
    assert!(fp.contains("audit-exclude-fill-v1:inv-tip-139"));
    assert!(fp.contains("lsp-semantic-v41:inv-tip-139-58-plus-real"));
    assert!(fp.contains("driver-gate-cr430-v1:inv-tip-139-real-behavioral"));
    assert!(fp.contains("stdlib-parity-pin-v1:117.0"));
}
