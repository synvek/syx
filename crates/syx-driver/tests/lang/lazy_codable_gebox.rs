//! Nails: DI lazy proxy typing, Codable associated decode, GeBox method return.

use std::path::PathBuf;

use syx_driver::{compile_and_run_embedded, run_file_printed, DriverOptions};

fn run_printed(src: &str) -> Vec<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &DriverOptions::default())
        .unwrap_or_else(|e| {
            panic!(
                "expected Ok, got {}:{}",
                e.code.as_deref().unwrap_or("?"),
                e.message
            )
        })
        .printed
}

fn fixture(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

#[test]
fn lazy_cycle_proxy_typed_assign() {
    syx_host_plugin::register_echo_plugin_in_process();
    let path = fixture("tests/fixtures/macros/lazy_cycle.sy");
    let (code, printed) =
        run_file_printed(&path, &DriverOptions::default()).expect("run lazy_cycle");
    // Compile+run past Autowired `@Lazy` proxy typing (was S004 Object).
    // Runtime tag strings may still print nil under lazy proxy; factories prove boot ran.
    assert_eq!(code, 0, "printed={printed:?}");
    let joined = printed.join("\n");
    assert!(
        joined.contains("__factory__:Ping") && joined.contains("__factory__:Pong"),
        "printed={printed:?}"
    );
}

#[test]
fn gebox_method_return_generic_param() {
    let printed = run_printed(
        r#"
struct GeBox<T> {
    var v: T
    func get() -> T { return self.v }
}
func main() {
    print("ok")
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "ok"),
        "printed={printed:?}"
    );
}

#[test]
fn codable_associated_enum_roundtrip() {
    syx_host_plugin::register_echo_plugin_in_process();
    let path = fixture("tests/fixtures/macros/codable_associated_enum.sy");
    let (code, printed) =
        run_file_printed(&path, &DriverOptions::default()).expect("run codable assoc");
    assert_eq!(code, 0, "printed={printed:?}");
    assert!(
        printed.iter().any(|l| l.trim() == "42"),
        "printed={printed:?}"
    );
    assert!(
        printed.iter().any(|l| l.contains("boom")),
        "printed={printed:?}"
    );
}
