//! Residual nails: if-let unwrap, HOF `_` hole, typealias, class init args, CFG.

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
fn p0d_if_let_binding_unwrapped() {
    let printed = run_printed(
        r#"
func maybeIncrement(_ x: Int?) -> Int {
    if let v = x {
        return v + 1
    } else {
        return 0
    }
}
func main() {
    print(maybeIncrement(1))
    print(maybeIncrement(nil))
}
"#,
    );
    assert_eq!(
        printed.iter().map(|s| s.trim()).collect::<Vec<_>>(),
        ["2", "0"],
        "printed={printed:?}"
    );
}

#[test]
fn p0d_array_map_reduce_closure_params() {
    let printed = run_printed(
        r#"
func warmPath(_ arr: Array<Int>) -> Int {
    let doubled = arr.map({ (x) in return x * 2 })
    return doubled.reduce(0, { (acc, x) in return acc + x })
}
func main() {
    print(warmPath([1, 2, 3]))
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "12"),
        "printed={printed:?}"
    );
}

#[test]
fn p0d_typealias_param_accepts_underlying() {
    let printed = run_printed(
        r#"
typealias Handle = Int
func register(h: Handle) {
    print(h)
}
func main() {
    register(h: 42)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "42"),
        "printed={printed:?}"
    );
}

#[test]
fn p0d_class_init_param_not_field_pad() {
    let printed = run_printed(
        r#"
class CircleInit {
    var radius: Double
    var area: Double
    init(radius: Double) {
        self.radius = radius
        self.area = radius * radius
    }
}
func main() {
    let c = CircleInit(radius: 5.0)
    print(c.radius)
    print(c.area)
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "5" || l.trim() == "5.0"),
        "printed={printed:?}"
    );
    assert!(
        printed
            .iter()
            .any(|l| l.trim() == "25" || l.trim() == "25.0"),
        "printed={printed:?}"
    );
}

#[test]
fn p0d_if_case_payload_ok() {
    let printed = run_printed(
        r#"
enum NetworkResult {
    success
    failure(code: Int, msg: String)
}
func is404(_ r: NetworkResult) -> Bool {
    if case .failure(let payload) = r {
        print(payload)
        return true
    }
    return false
}
func main() {
    print(is404(NetworkResult.failure(code: 404, msg: "Not Found")))
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "true"),
        "printed={printed:?}"
    );
}

#[test]
fn p0d_switch_enum_describe() {
    let printed = run_printed(
        r#"
enum GameState {
    menu
    playing
    paused
    gameOver(score: Int)
}
func describeState(_ s: GameState) -> String {
    switch s {
    case .menu: return "menu"
    case .playing: return "playing"
    case .paused: return "paused"
    case .gameOver(let score): return "game over \(score)"
    }
}
func main() {
    print(describeState(GameState.menu))
    print(describeState(GameState.gameOver(score: 9)))
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.contains("menu")),
        "printed={printed:?}"
    );
    assert!(
        printed.iter().any(|l| l.contains("game over")),
        "printed={printed:?}"
    );
}

#[test]
fn p0d_compound_assign_in_while_ok() {
    let printed = run_printed(
        r#"
func sumTo(_ n: Int) -> Int {
    var s = 0
    var i = 0
    while i < n {
        s += i
        i += 1
    }
    return s
}
func main() {
    print(sumTo(5))
}
"#,
    );
    assert!(
        printed.iter().any(|l| l.trim() == "10"),
        "printed={printed:?}"
    );
}
