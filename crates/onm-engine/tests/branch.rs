//! CTL-003: validate all potential calls, execute only the selected one.
use onm_core::{Graph, GraphRef, Node, Op, Project, Subgraph, Type, Value, validate_project};
use onm_engine::{debug_project, run_project};
use std::collections::BTreeMap;

fn node(id: &str, op: Op, inputs: &[&str]) -> Node {
    Node {
        id: id.into(),
        label: String::new(),
        op,
        inputs: inputs.iter().map(|s| (*s).into()).collect(),
        after: vec![],
    }
}

fn key(id: &str) -> GraphRef {
    GraphRef {
        id: id.into(),
        version: 1,
    }
}

fn param(index: usize, ty: Type) -> Op {
    Op::Param {
        index,
        ty,
        default: None,
    }
}

fn body(id: &str, op: Op) -> Subgraph {
    Subgraph {
        id: id.into(),
        version: 1,
        graph: Graph {
            nodes: vec![
                node("x", param(0, Type::Number), &[]),
                node("y", param(1, Type::Number), &[]),
                node("result", op, &["x", "y"]),
            ],
        },
        output: "result".into(),
        exports: vec![],
        stop: None,
    }
}

fn fixture(selector: Value, op: Op, y: f64) -> Project {
    let nodes = vec![
        node("selector", Op::Constant(selector), &[]),
        node("a", Op::Constant(Value::Number(12.)), &[]),
        node("b", Op::Constant(Value::Number(y)), &[]),
        node("choose", op, &["selector", "a", "b"]),
        node("out", Op::Display, &["choose"]),
    ];
    Project {
        schema_version: 2,
        graph: Graph { nodes },
        subgraphs: vec![],
        layout: BTreeMap::new(),
    }
}

fn boolean(flag: bool) -> Project {
    let op = Op::Branch {
        when_true: key("divide"),
        when_false: key("subtract"),
    };
    let mut p = fixture(Value::Bool(flag), op, 0.);
    p.subgraphs = vec![body("divide", Op::Divide), body("subtract", Op::Subtract)];
    p
}

fn text(label: &str) -> Project {
    let op = Op::TextBranch {
        arms: BTreeMap::from([
            ("測定開始".into(), key("start")),
            ("Start".into(), key("start")),
            ("停止".into(), key("stop")),
            ("が".into(), key("stop")),
        ]),
        default: key("other"),
    };
    let mut p = fixture(Value::Text(label.into()), op, 3.);
    p.subgraphs = vec![
        body("start", Op::Add),
        body("stop", Op::Subtract),
        body("other", Op::Multiply),
    ];
    p
}

fn selected(p: &Project, id: &str, expected: f64) {
    validate_project(p).unwrap();
    let bytes = p.to_v2_bytes().unwrap();
    let reopened = Project::read(&bytes).unwrap();
    assert_eq!(reopened.to_v2_bytes().unwrap(), bytes);
    let mut visits = vec![];
    let observed = debug_project(&reopened, &mut |e| {
        if let Some(graph) = e.graph {
            assert_eq!(graph, &key(id));
            if e.output.is_none() {
                visits.push(e.node.id.clone());
            }
        }
        Ok(())
    })
    .unwrap();
    visits.sort();
    assert_eq!(visits, ["result", "x", "y"]);
    assert_eq!(observed.outputs["out"], Value::Number(expected));
    for jobs in [1, 4] {
        let report = run_project(&reopened, jobs).unwrap();
        assert_eq!(report.outputs, observed.outputs);
        assert_eq!(report.trace.len(), reopened.graph.nodes.len() + 3);
        assert_eq!(report.trace.iter().filter(|m| m.id == "choose").count(), 1);
    }
}

#[test]
fn division_by_zero_is_local_to_the_selected_arm() {
    selected(&boolean(false), "subtract", 12.);
    let mut p = boolean(true);
    validate_project(&p).unwrap();
    for jobs in [1, 4] {
        assert_eq!(run_project(&p, jobs).unwrap_err().code, "DIV_ZERO");
    }
    p.graph.nodes[2].op = Op::Constant(Value::Number(3.));
    selected(&p, "divide", 4.);
}

#[test]
fn text_dispatch_is_exact_and_preserves_utf8_keys() {
    for (label, id, expected) in [
        ("測定開始", "start", 15.),
        ("Start", "start", 15.),
        ("停止", "stop", 9.),
        ("が", "stop", 9.),
        ("か\u{3099}", "other", 36.),
        ("start", "other", 36.),
        (" 測定開始", "other", 36.),
        ("", "other", 36.),
    ] {
        selected(&text(label), id, expected);
    }
}

#[test]
fn duplicate_decoded_arm_keys_are_rejected_on_load() {
    let bytes = text("停止").to_v2_bytes().unwrap();
    let json = String::from_utf8(bytes).unwrap();
    let duplicate = json.replacen(
        r#""Start""#,
        r#""\u0053tart":{"id":"stop","version":1},"Start""#,
        1,
    );
    assert_ne!(duplicate, json);
    assert!(Project::read(duplicate.as_bytes()).is_err());
}

fn rejected(p: Project) {
    assert!(validate_project(&p).is_err());
    let mut events = 0;
    assert!(
        debug_project(&p, &mut |_| {
            events += 1;
            Ok(())
        })
        .is_err()
    );
    assert_eq!(events, 0);
}

#[test]
fn check_all_signatures_even_for_unselected_bodies() {
    for (p, index) in [(boolean(false), 0), (text("Start"), 1), (text("停止"), 2)] {
        let mut wrong_output = p.clone();
        wrong_output.subgraphs[index].graph.nodes[2].op = Op::Greater;
        rejected(wrong_output);

        // Keep this body internally valid. Only the caller's second argument mismatches.
        let mut wrong_input = p.clone();
        let nodes = &mut wrong_input.subgraphs[index].graph.nodes;
        nodes[1].op = param(1, Type::Text);
        nodes[2].inputs = vec!["x".into(), "x".into()];
        rejected(wrong_input);

        let mut missing = p.clone();
        missing.subgraphs.remove(index);
        rejected(missing);

        let mut recursive = p;
        let id = recursive.subgraphs[index].key();
        recursive.subgraphs[index].graph.nodes[2].op = Op::Call(id);
        rejected(recursive);
    }
}

#[test]
fn reject_wrong_selector_and_missing_arguments() {
    for mut p in [boolean(false), text("停止")] {
        let mut wrong = p.clone();
        wrong.graph.nodes[0].op = Op::Constant(Value::Number(0.));
        rejected(wrong);
        p.graph.nodes[3].inputs.pop();
        rejected(p);
    }
}

#[test]
fn unselected_branch_edge_also_counts_for_recursion() {
    let mut p = boolean(false);
    let nodes = &mut p.subgraphs[0].graph.nodes;
    nodes.push(node("flag", Op::Constant(Value::Bool(false)), &[]));
    nodes[2].op = Op::Branch {
        when_true: key("divide"),
        when_false: key("subtract"),
    };
    nodes[2].inputs.insert(0, "flag".into());
    rejected(p);
}

#[test]
fn reject_legacy_version_and_invalid_branch_shapes() {
    for (p, field) in [(boolean(false), "when_true"), (text("停止"), "default")] {
        let doc = String::from_utf8(p.to_v2_bytes().unwrap()).unwrap();
        let old = doc.replacen("\"schema_version\": 2", "\"schema_version\": 1", 1);
        assert_ne!(old, doc);
        assert!(Project::read(old.as_bytes()).is_err());
        let key = format!("\"{field}\": ");
        let start = doc.find(&key).unwrap() + key.len();
        let end = start + doc[start..].find('}').unwrap() + 1;
        let mut malformed = doc;
        malformed.replace_range(start..end, r#"["stop",1]"#);
        assert!(Project::read(malformed.as_bytes()).is_err());
    }
}
