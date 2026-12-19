//! Top-level `print(...)` desugars to `__syx_main_top_level`; inlining that
//! void helper must still leave a value for the caller `Pop` (MIR024).

use std::io::Write;

#[test]
fn top_level_print_checks_and_runs() {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(b"print(\"hi\")\n").expect("write");
    let path = f.into_temp_path().keep().expect("keep");
    let checked = syx_driver::check_file_with_options(&path, &syx_driver::DriverOptions::default());
    let ran = syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default());
    let _ = std::fs::remove_file(&path);
    checked.unwrap_or_else(|errs| {
        let e = &errs[0];
        panic!(
            "expected check Ok, got {}:{}",
            e.code.as_deref().unwrap_or("?"),
            e.message
        )
    });
    let (_code, printed) = ran.unwrap_or_else(|e| {
        panic!(
            "expected run Ok, got {}:{}",
            e.code.as_deref().unwrap_or("?"),
            e.message
        )
    });
    assert!(
        printed.iter().any(|line| line == "hi"),
        "printed={printed:?}"
    );
}
