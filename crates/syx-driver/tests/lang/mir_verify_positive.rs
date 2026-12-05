//! P1-1a: positive MIR — tutorial-shaped source survives `verify_mir` (via unify).

use syx_driver::{compile_and_run_embedded, DriverOptions};

#[test]
fn verify_mir_accepts_basic_program() {
    syx_host_plugin::register_echo_plugin_in_process();
    let printed = compile_and_run_embedded(
        r#"
func main() {
    print(1 + 2)
}
"#,
        &DriverOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "expected Ok through verify_mir, got {}:{}",
            e.code.as_deref().unwrap_or("?"),
            e.message
        )
    })
    .printed;
    assert!(
        printed.iter().any(|l| l.trim() == "3"),
        "printed={printed:?}"
    );
}
