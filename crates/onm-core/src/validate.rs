use crate::{Diagnostic, Graph, Node, Op, Plan, Type, Value};
use std::collections::BTreeMap;

fn output_type(node: &Node, inputs: &[Type]) -> Result<Type, Diagnostic> {
    use Type::{Bool, Number, Text};

    let error = |code| Diagnostic::new(code, &node.id);
    let check_value = |value: &Value| {
        if matches!(value, Value::Number(n) if !n.is_finite()) {
            Err(error("NON_FINITE"))
        } else {
            Ok(value.ty())
        }
    };
    let signature = |expected: &[Type], output| {
        if inputs.len() != expected.len() {
            Err(error("ARITY"))
        } else if inputs != expected {
            Err(error("TYPE"))
        } else {
            Ok(output)
        }
    };

    match &node.op {
        Op::Constant(value) => signature(&[], check_value(value)?),
        Op::Add | Op::Multiply | Op::Divide => signature(&[Number, Number], Number),
        Op::Greater => signature(&[Number, Number], Bool),
        Op::Concat => signature(&[Text, Text], Text),
        Op::Length | Op::ByteLength => signature(&[Text], Number),
        Op::Case { arms, default } => {
            let output = signature(&[Text], check_value(default)?)?;
            for value in arms.values() {
                if check_value(value)? != output {
                    return Err(error("TYPE"));
                }
            }
            Ok(output)
        }
        Op::Display => match inputs {
            [ty] => Ok(*ty),
            _ => Err(error("ARITY")),
        },
    }
}

/// Check the graph and group its node indices into dependency levels.
/// Within each level only the stable ID determines the order.
pub fn validate(graph: &Graph) -> Result<Plan, Diagnostic> {
    let nodes = &graph.nodes;
    let mut ids = BTreeMap::new();
    for (i, node) in nodes.iter().enumerate() {
        if node.id.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", &node.id));
        }
        if ids.insert(node.id.as_str(), i).is_some() {
            return Err(Diagnostic::new("DUPLICATE_ID", &node.id));
        }
    }

    let mut pending = vec![0usize; nodes.len()];
    let mut consumers = vec![Vec::new(); nodes.len()];
    let mut ready = Vec::new();
    for &i in ids.values() {
        let node = &nodes[i];
        // Count each occurrence, including a source wired to both input ports.
        for id in node.inputs.iter().chain(&node.after) {
            let Some(&source) = ids.get(id.as_str()) else {
                return Err(Diagnostic::new("UNKNOWN_NODE", &node.id));
            };
            consumers[source].push(i);
            pending[i] += 1;
        }
        if pending[i] == 0 {
            ready.push(i);
        }
    }

    let mut outputs = BTreeMap::new();
    let mut levels = Vec::new();
    while !ready.is_empty() {
        let mut next = Vec::new();
        for &i in &ready {
            let node = &nodes[i];
            let inputs: Vec<_> = node.inputs.iter().map(|id| outputs[id.as_str()]).collect();
            outputs.insert(node.id.as_str(), output_type(node, &inputs)?);
            for &consumer in &consumers[i] {
                pending[consumer] -= 1;
                if pending[consumer] == 0 {
                    next.push(consumer);
                }
            }
        }
        next.sort_unstable_by_key(|&i| &nodes[i].id);
        levels.push(ready);
        ready = next;
    }

    // A blocked consumer need not be on the cycle. Follow unresolved predecessors
    // until a node repeats, without recursing on potentially deep user graphs.
    if let Some(&start) = ids.values().find(|&&i| pending[i] != 0) {
        let mut seen = vec![false; nodes.len()];
        let mut i = start;
        while !seen[i] {
            seen[i] = true;
            let node = &nodes[i];
            i = node
                .inputs
                .iter()
                .chain(&node.after)
                .map(|id| ids[id.as_str()])
                .find(|&source| pending[source] != 0)
                .expect("pending edge has an unresolved predecessor");
        }
        return Err(Diagnostic::new("CYCLE", &nodes[i].id));
    }
    Ok(Plan { levels })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, op: Op, inputs: &[&str]) -> Node {
        Node {
            id: id.into(),
            label: String::new(),
            op,
            inputs: inputs.iter().map(|s| s.to_string()).collect(),
            after: vec![],
        }
    }

    fn number(id: &str) -> Node {
        node(id, Op::Constant(Value::Number(1.0)), &[])
    }

    fn reject(nodes: Vec<Node>, code: &'static str, id: &str) {
        assert_eq!(
            validate(&Graph { nodes }).err(),
            Some(Diagnostic::new(code, id))
        );
    }

    #[test]
    fn empty_graph_and_invalid_ids() {
        assert!(
            validate(&Graph { nodes: vec![] })
                .unwrap()
                .levels
                .is_empty()
        );
        for id in ["", "  "] {
            reject(vec![number(id)], "EMPTY_ID", id);
        }
        reject(vec![number("a"), number("a")], "DUPLICATE_ID", "a");
        reject(
            vec![node("a", Op::Display, &["missing"])],
            "UNKNOWN_NODE",
            "a",
        );
        let mut n = number("a");
        n.after.push("missing".into());
        reject(vec![n], "UNKNOWN_NODE", "a");
    }

    #[test]
    fn levels_sort_by_id_and_count_repeated_edges() {
        let mut sum = node("c", Op::Add, &["b", "b"]);
        sum.after.push("b".into());
        let mut gate = number("e");
        gate.after.push("c".into());
        let mut graph = Graph {
            nodes: vec![
                sum,
                number("b"),
                gate,
                node("d", Op::Display, &["a"]),
                number("a"),
            ],
        };
        for _ in 0..2 {
            let levels = validate(&graph).unwrap().levels;
            let names: Vec<Vec<_>> = levels
                .iter()
                .map(|level| level.iter().map(|&i| graph.nodes[i].id.as_str()).collect())
                .collect();
            assert_eq!(names, [vec!["a", "b"], vec!["c", "d"], vec!["e"]]);
            graph.nodes.reverse();
        }
    }

    #[test]
    fn cycles_include_control_edges_and_exclude_blocked_consumers() {
        let mut b = number("b");
        b.after.push("c".into());
        reject(
            vec![
                node("a", Op::Display, &["b"]),
                b,
                node("c", Op::Display, &["b"]),
            ],
            "CYCLE",
            "b",
        );
        reject(vec![node("x", Op::Display, &["x"])], "CYCLE", "x");
    }

    #[test]
    fn signatures_and_type_propagation() {
        let text = node("s", Op::Constant(Value::Text("日".into())), &[]);
        for op in [Op::Add, Op::Multiply, Op::Divide, Op::Greater] {
            reject(
                vec![number("a"), node("x", op.clone(), &["a"])],
                "ARITY",
                "x",
            );
            reject(
                vec![number("a"), text.clone(), node("x", op, &["a", "s"])],
                "TYPE",
                "x",
            );
        }
        for op in [Op::ByteLength, Op::Length, Op::Display] {
            reject(vec![node("x", op, &[])], "ARITY", "x");
        }
        reject(
            vec![number("a"), node("x", Op::Concat, &["a", "a"])],
            "TYPE",
            "x",
        );
        reject(
            vec![
                number("a"),
                node("x", Op::Constant(Value::Bool(true)), &["a"]),
            ],
            "ARITY",
            "x",
        );
        let mut nodes = vec![
            text,
            node("d", Op::Display, &["s"]),
            node("t", Op::Concat, &["s", "d"]),
            node("n", Op::Length, &["t"]),
            node("m", Op::ByteLength, &["s"]),
            node("b", Op::Greater, &["m", "n"]),
            node("v", Op::Display, &["b"]),
        ];
        validate(&Graph {
            nodes: nodes.clone(),
        })
        .unwrap();
        nodes.push(node("x", Op::Multiply, &["v", "n"]));
        reject(nodes, "TYPE", "x");
    }

    #[test]
    fn case_checks_all_arms_even_if_not_selected() {
        let case = |arm, default| {
            node(
                "x",
                Op::Case {
                    arms: BTreeMap::from([("unused".into(), arm)]),
                    default,
                },
                &["s"],
            )
        };
        let s = node("s", Op::Constant(Value::Text(String::new())), &[]);
        let zero = Value::Number(0.0);
        reject(
            vec![s.clone(), case(Value::Bool(true), zero.clone())],
            "TYPE",
            "x",
        );
        reject(
            vec![number("s"), case(zero.clone(), zero.clone())],
            "TYPE",
            "x",
        );
        for n in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let value = Value::Number(n);
            reject(
                vec![node("x", Op::Constant(value.clone()), &[])],
                "NON_FINITE",
                "x",
            );
            reject(
                vec![s.clone(), case(value.clone(), zero.clone())],
                "NON_FINITE",
                "x",
            );
            reject(
                vec![s.clone(), case(zero.clone(), value)],
                "NON_FINITE",
                "x",
            );
        }
        validate(&Graph {
            nodes: vec![
                s,
                case(zero.clone(), zero),
                node("y", Op::Divide, &["x", "x"]),
            ],
        })
        .unwrap();
    }
}
