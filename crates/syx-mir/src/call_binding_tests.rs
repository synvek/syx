//! Call-resolution table drives member dispatch when span→type is absent.
//! Without the binding, `make().dist()` has no receiver type and falls through
//! to MIR090 (strict) or ObjectGet("dist") (non-strict) — a nil result.

use indexmap::{IndexMap, IndexSet};
use syx_diagnostics::SourceFile;
use syx_parser::Parser;
use syx_semantic::{CallBinding, SemanticAnalyzer};

use crate::{lower_module_with_call_bindings, MirCallBinding, MirModule};

const SRC: &str = r#"
struct Point {
    var x: Int
    func dist() -> Int { return self.x }
}
func make() -> Point { return Point(x: 4) }
func main() {
    print(make().dist())
}
"#;

fn bindings_from(sema: &SemanticAnalyzer) -> IndexMap<(u32, u32), MirCallBinding> {
    sema.call_resolutions
        .iter()
        .map(|(&key, binding)| {
            let mapped = match binding {
                CallBinding::Free(name) => MirCallBinding::Free(name.clone()),
                CallBinding::Method { recv, method } => MirCallBinding::Method {
                    recv: recv.clone(),
                    method: method.clone(),
                },
            };
            (key, mapped)
        })
        .collect()
}

fn main_ops(mir: &MirModule) -> String {
    let main = mir
        .functions
        .iter()
        .find(|f| f.name == "main")
        .expect("main");
    main.blocks
        .iter()
        .flat_map(|b| b.instructions.iter())
        .map(|i| format!("{:?}", i.op))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn call_binding_dispatches_when_span_type_missing() {
    let module = Parser::parse(SourceFile::new("t.sy", SRC)).expect("parse");
    let sema = SemanticAnalyzer::analyze_collecting(&module);
    assert!(sema.errors.is_empty(), "semantic errors: {:?}", sema.errors);
    let bindings = bindings_from(&sema);
    assert!(
        bindings.values().any(|b| matches!(
            b,
            MirCallBinding::Method { recv, method }
                if recv == "Point" && method == "dist"
        )),
        "expected Point.dist binding, got {bindings:?}"
    );

    let mir = lower_module_with_call_bindings(
        &module,
        &IndexSet::new(),
        &IndexSet::new(),
        &IndexSet::new(),
        &IndexMap::new(),
        None,
        &IndexMap::new(),
        &bindings,
    )
    .expect("binding must resolve dist without span→type");
    let ops = main_ops(&mir);
    assert!(
        ops.contains("Point_dist"),
        "expected Call Point_dist, got:\n{ops}"
    );
    assert!(
        !ops.contains("ConstStr(\"dist\")"),
        "binding must not ObjectGet dist, got:\n{ops}"
    );

    let missed = lower_module_with_call_bindings(
        &module,
        &IndexSet::new(),
        &IndexSet::new(),
        &IndexSet::new(),
        &IndexMap::new(),
        None,
        &IndexMap::new(),
        &IndexMap::new(),
    );
    match missed {
        Err(err) => assert_eq!(
            err.code.as_deref(),
            Some("MIR090"),
            "empty tables should ICE, got {err:?}"
        ),
        Ok(mir) => {
            let ops = main_ops(&mir);
            assert!(
                ops.contains("ConstStr(\"dist\")"),
                "without a binding, dist falls through to ObjectGet, got:\n{ops}"
            );
            assert!(
                !ops.contains("Point_dist"),
                "without a binding, main must not Call Point_dist, got:\n{ops}"
            );
        }
    }
}
