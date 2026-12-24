//! ED-008: report one actual loop in producer-to-consumer order.
use onm_core::cycle::{CycleEdge, EdgeKind, cycle_path};
use onm_core::{Diagnostic, Graph, Node, Op, Project, Value};

fn node(id: &str, inputs: &[&str], after: &[&str]) -> Node {
    Node {
        id: id.into(),
        label: String::new(),
        op: match inputs.len() {
            0 => Op::Constant(Value::Number(1.0)),
            1 => Op::Display,
            2 => Op::Add,
            _ => unreachable!(),
        },
        inputs: inputs.iter().map(|s| (*s).into()).collect(),
        after: after.iter().map(|s| (*s).into()).collect(),
    }
}

fn edge(source: &str, target: &str, kind: EdgeKind, index: usize) -> CycleEdge {
    CycleEdge {
        source: source.into(),
        target: target.into(),
        kind,
        index,
    }
}

// The first edge can be anywhere on the loop. Reversing the direction or
// including a path from a downstream consumer is not a valid rotation.
fn check(nodes: Vec<Node>, expected: &[CycleEdge]) {
    let graph = Graph { nodes };
    let original = graph.clone();
    let mut actual = cycle_path(&graph).unwrap();
    assert_eq!(actual, cycle_path(&graph).unwrap());
    assert_eq!(graph, original);
    assert_eq!(actual.len(), expected.len());
    if let Some(first) = expected.first() {
        let start = actual
            .iter()
            .position(|e| e == first)
            .expect("missing edge");
        actual.rotate_left(start);
    }
    assert_eq!(actual, expected);
}

#[test]
fn self_dependencies_and_repeated_edges_prefer_first_input() {
    check(
        vec![node("計測", &["計測", "計測"], &["計測"])],
        &[edge("計測", "計測", EdgeKind::Input, 0)],
    );
    check(
        vec![node("wait", &[], &["wait"])],
        &[edge("wait", "wait", EdgeKind::After, 0)],
    );
}

#[test]
fn exclude_blocked_consumers_and_prefer_input_over_another_cycle() {
    check(
        vec![
            node("a", &["b"], &[]),
            node("b", &["c"], &[]),
            node("c", &["d"], &["c"]),
            node("d", &["c"], &[]),
            node("e", &[], &["b"]),
        ],
        &[
            edge("d", "c", EdgeKind::Input, 0),
            edge("c", "d", EdgeKind::Input, 0),
        ],
    );
}

#[test]
fn mixed_edges_have_forward_order_and_indices_local_to_each_list() {
    check(
        vec![
            node("a", &["ready", "c"], &[]),
            node("b", &["ready"], &["ready", "a"]),
            node("c", &["b"], &[]),
            node("ready", &[], &[]),
        ],
        &[
            edge("a", "b", EdgeKind::After, 1),
            edge("b", "c", EdgeKind::Input, 0),
            edge("c", "a", EdgeKind::Input, 1),
        ],
    );
}

#[test]
fn empty_graph_and_repeated_dependencies_are_acyclic() {
    check(vec![], &[]);
    check(
        vec![node("out", &["in", "in"], &["in"]), node("in", &[], &[])],
        &[],
    );
}

#[test]
fn previous_iteration_parameter_is_not_a_wire_back_to_the_loop() {
    let project: Project =
        serde_json::from_str(include_str!("../../../examples/early_exit.onm")).unwrap();
    assert!(cycle_path(&project.graph).unwrap().is_empty());
    assert!(cycle_path(&project.subgraphs[0].graph).unwrap().is_empty());
}

#[test]
fn bad_ids_are_reported_even_if_a_loop_is_already_present() {
    for (bad, code) in [
        (node("b", &["missing"], &[]), "UNKNOWN_NODE"),
        (node("b", &[], &["missing"]), "UNKNOWN_NODE"),
        (node("a", &[], &[]), "DUPLICATE_ID"),
        (node(" ", &[], &[]), "EMPTY_ID"),
    ] {
        let expected = Diagnostic::new(code, &bad.id);
        let graph = Graph {
            nodes: vec![node("a", &["a"], &[]), bad],
        };
        assert_eq!(cycle_path(&graph), Err(expected));
    }
}

#[test]
fn deep_dependency_walk_does_not_need_a_recursive_call_per_node() {
    const LEN: usize = 20_000;
    let mut nodes = (0..LEN)
        .map(|i| {
            node(
                &format!("n{i:05}"),
                &[],
                &[&format!("n{:05}", (i + 1) % LEN)],
            )
        })
        .collect::<Vec<_>>();
    let path = cycle_path(&Graph {
        nodes: nodes.clone(),
    })
    .unwrap();
    assert_eq!(path.len(), LEN);
    for (i, step) in path.iter().enumerate() {
        assert_eq!(step.target, path[(i + 1) % LEN].source);
        assert_eq!(step.kind, EdgeKind::After);
        assert_eq!(step.index, 0);
    }
    nodes.last_mut().unwrap().after.clear();
    assert!(cycle_path(&Graph { nodes }).unwrap().is_empty());
}
