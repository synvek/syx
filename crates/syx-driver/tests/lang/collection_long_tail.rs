//! Dictionary.mapValues / merge, Set.subtracting, Array.remove(at:).
//! Interpreter (`SYX_JIT_TIER2` default off). Does not re-enable JIT.

use std::io::Write;

fn write_temp(src: &str) -> std::path::PathBuf {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    f.into_temp_path().keep().expect("keep")
}

fn run_lines(src: &str) -> Vec<String> {
    let path = write_temp(src);
    let (code, printed) =
        syx_driver::run_file_printed(&path, &syx_driver::DriverOptions::default())
            .unwrap_or_else(|e| panic!("run failed: {e}"));
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    let _ = std::fs::remove_file(&path);
    printed.into_iter().map(|s| s.trim().to_string()).collect()
}

#[test]
fn dict_map_values_keeps_keys() {
    let lines = run_lines(
        r#"
func main() {
    let d: Dictionary<String, Int> = ["a": 1, "b": 3]
    let m = d.mapValues({ $0 * 2 })
    print(m["a"])
    print(m["b"])
    print(d["a"])
    print(m.count)
}
"#,
    );
    assert_eq!(lines, ["2", "6", "1", "2"]);
}

#[test]
fn dict_merge_overwrites_other_keys() {
    let lines = run_lines(
        r#"
func main() {
    let d: Dictionary<String, Int> = ["a": 1, "b": 3]
    let other: Dictionary<String, Int> = ["b": 9, "c": 4]
    let m = d.merge(other)
    print(m["a"])
    print(m["b"])
    print(m["c"])
    print(m.count)
    print(d["b"])
    print(d.count)
    let byId: Dictionary<Int, Int> = [1: 10, 2: 20]
    let extra: Dictionary<Int, Int> = [2: 99, 3: 30]
    let n = byId.merge(extra)
    print(n[1])
    print(n[2])
    print(n[3])
    print(n.count)
    print(byId[2])
}
"#,
    );
    assert_eq!(
        lines,
        ["1", "9", "4", "3", "3", "2", "10", "99", "30", "3", "20"]
    );
}

#[test]
fn set_subtracting_drops_members() {
    let lines = run_lines(
        r#"
func main() {
    let a: Set<Int> = [1, 2, 3]
    let b: Set<Int> = [2]
    let d = a.subtracting(b)
    print(d.count)
    print(d.contains(1))
    print(d.contains(2))
    print(d.contains(3))
    print(a.count)
    print(a.contains(2))
}
"#,
    );
    assert_eq!(lines, ["2", "true", "false", "true", "3", "true"]);
}

#[test]
fn array_remove_at_returns_element() {
    let lines = run_lines(
        r#"
func main() {
    var a: Array<Int> = [10, 20, 30]
    let removed = a.remove(at: 1)
    print(removed)
    print(a)
    let first = a.remove(at: 0)
    print(first)
    print(a)
}
"#,
    );
    assert_eq!(lines, ["20", "[10, 30]", "10", "[30]"]);
}

#[test]
fn array_remove_at_oob_is_r003() {
    syx_host_plugin::register_echo_plugin_in_process();
    let err = syx_driver::compile_and_run_embedded(
        r#"
func main() {
    var a: Array<Int> = [1]
    let _ = a.remove(at: 1)
}
"#,
        &syx_driver::DriverOptions::default(),
    )
    .expect_err("oob remove");
    assert_eq!(err.code.as_deref(), Some("R003"));
    assert!(
        err.message.contains("out of bounds"),
        "message={}",
        err.message
    );
}
