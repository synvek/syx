//! Dictionary.forEach and Set.forEach.
//! Interpreter (`SYX_JIT_TIER2` default off). Does not re-enable JIT.
//! The shared walk matches on VM bytecode and native MIR.

use std::io::Write;

use syx_driver::DriverOptions;

fn write_temp(src: &str) -> std::path::PathBuf {
    let mut f = tempfile::NamedTempFile::new().expect("temp");
    f.write_all(src.as_bytes()).expect("write");
    f.into_temp_path().keep().expect("keep")
}

fn trim_lines(lines: Vec<String>) -> Vec<String> {
    lines.into_iter().map(|s| s.trim().to_string()).collect()
}

fn run_vm_file(src: &str) -> Vec<String> {
    let path = write_temp(src);
    let (code, printed) = syx_driver::run_file_printed(&path, &DriverOptions::default())
        .unwrap_or_else(|e| panic!("vm run failed: {e}"));
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    let _ = std::fs::remove_file(&path);
    trim_lines(printed)
}

fn run_mir_file(src: &str) -> Vec<String> {
    let path = write_temp(src);
    let (code, printed) = syx_driver::run_native_mir_file_printed(&path, &DriverOptions::default())
        .unwrap_or_else(|e| panic!("mir run failed: {e}"));
    assert_eq!(code, 0, "exit {code}, printed={printed:?}");
    let _ = std::fs::remove_file(&path);
    trim_lines(printed)
}

const WALK: &str = r#"
func main() {
    let d: Dictionary<String, Int> = ["b": 2, "a": 1]
    d.forEach({ (k: String, v: Int) -> Void in print(k) })
    d.forEach({ (k: String, v: Int) -> Void in print(v) })
    print(d.count)
    print(d["b"])

    var n = 0
    let empty: Dictionary<String, Int> = [:]
    empty.forEach({
        n = n + 1
        print($0)
    })
    print(n)

    let byId: Dictionary<Int, Int> = [2: 20, 1: 10]
    byId.forEach({
        print($0)
        print($1)
    })
    print(byId.count)

    let s: Set<Int> = [3, 1, 2]
    s.forEach({ (x: Int) -> Void in print(x) })
    print(s.count)
    print(s.contains(1))

    var m = 0
    let none: Set<Int> = []
    none.forEach({
        m = m + 1
        print($0)
    })
    print(m)

    let pairs: Dictionary<String, Int> = ["a": 10, "c": 30]
    pairs.forEach({
        print($0)
        print($1)
    })
}
"#;

#[test]
fn dict_and_set_for_each_visit_entries() {
    let lines = run_vm_file(WALK);
    assert_eq!(
        lines,
        [
            "a", "b", "1", "2", "2", "2", "0", "1", "10", "2", "20", "2", "3", "1", "2", "3",
            "true", "0", "a", "10", "c", "30",
        ]
    );
}

#[test]
fn dict_and_set_for_each_closure_can_accumulate() {
    let lines = run_vm_file(
        r#"
func main() {
    let byId: Dictionary<Int, Int> = [2: 20, 1: 10]
    var sum = 0
    byId.forEach({ sum = sum + $1 })
    print(sum)
    print(byId.count)
    var n = 0
    let s: Set<Int> = [3, 1, 2]
    s.forEach({ n = n + $0 })
    print(n)
    print(s.count)
}
"#,
    );
    assert_eq!(lines, ["30", "2", "6", "3"]);
}

#[test]
fn dict_and_set_for_each_mir_matches_vm() {
    let vm = run_vm_file(WALK);
    let mir = run_mir_file(WALK);
    assert_eq!(mir, vm);
}
