//! P0b2 D8: struct protocol conformances → existential assign / Array<Proto>.

use syx_driver::{compile_and_run_embedded, DriverOptions};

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

fn run_err_code(src: &str) -> Option<String> {
    syx_host_plugin::register_echo_plugin_in_process();
    compile_and_run_embedded(src, &DriverOptions::default())
        .err()
        .and_then(|e| e.code)
}

#[test]
fn p0b2_struct_assign_to_protocol_ok() {
    let printed = run_printed(
        r#"
protocol Shape {
    func area() -> Double
}
struct Sq: Shape {
    var s: Double
    func area() -> Double { return self.s * self.s }
}
func main() {
    let a: Shape = Sq(s: 2.0)
    print(a.area())
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "4" || l.trim() == "4.0"),
        "printed={printed:?}"
    );
}

#[test]
fn p0b2_struct_array_of_protocol_ok() {
    let printed = run_printed(
        r#"
protocol Shape {
    func area() -> Double
}
struct Sq: Shape {
    var s: Double
    func area() -> Double { return self.s * self.s }
}
func main() {
    let arr: Array<Shape> = [Sq(s: 2.0)]
    print(arr.count)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "1"),
        "printed={printed:?}"
    );
}

#[test]
fn p0b2_struct_nonconforming_array_s014() {
    let code = run_err_code(
        r#"
protocol Shape {
    func area() -> Double
}
struct Sq {
    var s: Double
}
func main() {
    let arr: Array<Shape> = [Sq(s: 2.0)]
    print(arr.count)
}
"#,
    );
    assert_eq!(code.as_deref(), Some("S014"), "got={code:?}");
}
