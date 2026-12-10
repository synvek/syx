//! P1-4 **permanent contract gate** (`P1-4-internal-id-leak-accept`):
//! user-facing diagnostics must not leak internal window ids (`C-*`)
//! or embedded phase stamps (`Phase NNN`). Also gates string literals in
//! product crates that feed those messages.
//!
//! The `Phase ` / `C-` needles in this file are **intentional** and must not be
//! weakened, deleted, or rewritten to `Ladder` — this module is not a Phase-salt
//! scrub / Ladder-narrative hygiene target. Do not soften `assert_no_internal_ids`
//! or the product-crate string scan.

use smol_str::SmolStr;
use syx_driver::{check_file_with_options, compile_file_with_options, DriverOptions};
use syx_mir::{verify_mir_stack_floor, MirFunction, MirInstr, MirModule, MirOp};

fn opts() -> DriverOptions {
    DriverOptions::default()
}

fn fixture(rel: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/{rel}"))
}

fn contains_c_id(text: &str) -> bool {
    // Permanent needle: boundary `C-` + digit. Do not weaken.
    let b = text.as_bytes();
    let mut i = 0;
    while i + 2 < b.len() {
        let at_bound = i == 0 || !b[i - 1].is_ascii_alphanumeric();
        if at_bound && b[i] == b'C' && b[i + 1] == b'-' && b[i + 2].is_ascii_digit() {
            return true;
        }
        i += 1;
    }
    false
}

fn contains_phase_stamp(text: &str) -> bool {
    // Permanent needle: "Phase NNN" / "Phase NN" (≥2 digits). Keep `Phase ` — ≠ Ladder scrub.
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 7 <= bytes.len() {
        if &bytes[i..i + 6] == b"Phase " {
            let mut j = i + 6;
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            let n = j - start;
            if n >= 2 && n <= 3 {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn assert_no_internal_ids(text: &str, context: &str) {
    assert!(
        !contains_c_id(text),
        "{context}: leaked internal C-* id: {text}"
    );
    assert!(
        !contains_phase_stamp(text),
        "{context}: leaked embedded Phase NNN: {text}"
    );
}

#[test]
fn diag_fixture_displays_have_no_internal_ids() {
    syx_host_plugin::register_echo_plugin_in_process();
    let cases: &[(&str, &str)] = &[
        ("lang/diag_no_unknown_leak.sy", "check"),
        ("lang/diag_c020_has_span.sy", "compile"),
        ("lang/diag_mir001_has_span.sy", "compile"),
    ];
    for (rel, mode) in cases {
        let path = fixture(rel);
        let text = match *mode {
            "check" => {
                let errs = check_file_with_options(&path, &opts()).expect_err(rel);
                errs.iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            _ => {
                let err = compile_file_with_options(&path, &opts()).expect_err(rel);
                err.to_string()
            }
        };
        assert_no_internal_ids(&text, rel);
    }
}

#[test]
fn mir_stack_floor_err_display_is_ice_without_internal_ids() {
    let mir = MirModule {
        functions: vec![MirFunction {
            name: SmolStr::new("bad_add"),
            param_count: 0,
            local_count: 0,
            entry: 0,
            blocks: vec![],
            instructions: vec![
                MirInstr {
                    dest: None,
                    op: MirOp::ConstI32(1),
                    span: None,
                },
                MirInstr {
                    dest: None,
                    op: MirOp::Add { kind: 0 },
                    span: None,
                },
                MirInstr {
                    dest: None,
                    op: MirOp::Return,
                    span: None,
                },
            ],
            local_names: vec![],
            local_types: vec![],
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }],
        ..Default::default()
    };
    let err = verify_mir_stack_floor(&mir).expect_err("Add underflow");
    let text = format!("{err}");
    assert!(
        text.to_lowercase().contains("internal compiler error"),
        "floor Err must use ICE tone: {text}"
    );
    assert_no_internal_ids(&text, "mir_stack_floor");
}

/// Strip `//` line comments and `/* */` blocks, then scan remaining double-quoted
/// string literals for `\bC-[0-9]`. Doc comments (`///`, `//!`) are treated as
/// line comments. Assert needle lives only in this test file (not scanned).
#[test]
fn product_crate_string_literals_forbid_c_ids() {
    let workspace = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root");
    let crates = [
        "crates/syx-codegen/src",
        "crates/syx-pkg/src",
        "crates/syx-macro/src",
        "crates/syx-wasm-emit/src",
    ];
    let mut leaks = Vec::new();
    for rel in crates {
        let dir = workspace.join(rel);
        for path in walkdir_rs(&dir) {
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let src = std::fs::read_to_string(&path).unwrap_or_default();
            let stripped = strip_rust_comments(&src);
            for (lit, line_hint) in double_quoted_literals(&stripped) {
                if contains_c_id(&lit) {
                    leaks.push(format!(
                        "{}:{line_hint}: {lit}",
                        path.strip_prefix(&workspace)
                            .unwrap_or(&path)
                            .display()
                    ));
                }
            }
        }
    }
    assert!(
        leaks.is_empty(),
        "product string literals must not contain C-[0-9]:\n{}",
        leaks.join("\n")
    );
}

fn walkdir_rs(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out
}

fn strip_rust_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut in_str = false;
    let mut in_block = false;
    while i < bytes.len() {
        if in_block {
            if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                out.push(' ');
                out.push(' ');
                i += 2;
                in_block = false;
                continue;
            }
            out.push(if bytes[i] == b'\n' { '\n' } else { ' ' });
            i += 1;
            continue;
        }
        if in_str {
            out.push(bytes[i] as char);
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            out.push(' ');
            out.push(' ');
            i += 2;
            in_block = true;
            continue;
        }
        if bytes[i] == b'"' {
            in_str = true;
            out.push('"');
            i += 1;
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn double_quoted_literals(src: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let mut line = 1;
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }
        let start_line = line;
        i += 1;
        let mut lit = String::new();
        while i < bytes.len() {
            if bytes[i] == b'\n' {
                line += 1;
            }
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                lit.push(bytes[i] as char);
                lit.push(bytes[i + 1] as char);
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                i += 1;
                break;
            }
            lit.push(bytes[i] as char);
            i += 1;
        }
        out.push((lit, start_line));
    }
    out
}
