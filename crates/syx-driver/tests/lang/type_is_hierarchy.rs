//! P0c D9: `is` / `as?` superclass upcast via TypeMetadata.parent.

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

#[test]
fn p0c_d9_dog_is_animal_true() {
    let printed = run_printed(
        r#"
class Animal { var name: String = "a" }
class Dog: Animal { var breed: String = "b" }
func main() {
    print(Dog() is Animal)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "true"),
        "printed={printed:?}"
    );
}

#[test]
fn p0c_d9_dog_is_any_true() {
    let printed = run_printed(
        r#"
class Animal { var name: String = "a" }
class Dog: Animal {}
func main() {
    print(Dog() is Any)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "true"),
        "printed={printed:?}"
    );
}

#[test]
fn p0c_d9_dog_is_unrelated_false() {
    let printed = run_printed(
        r#"
class Animal { var name: String = "a" }
class Cat { var lives: Int = 9 }
class Dog: Animal {}
func main() {
    print(Dog() is Cat)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "false"),
        "printed={printed:?}"
    );
}

#[test]
fn p0c_d9_as_optional_upcast_ok() {
    let printed = run_printed(
        r#"
class Animal { var name: String = "a" }
class Dog: Animal { var breed: String = "lab" }
func main() {
    let d = Dog()
    if let a = d as? Animal {
        print(a.name)
    } else {
        print("nil")
    }
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "a"),
        "printed={printed:?}"
    );
}
