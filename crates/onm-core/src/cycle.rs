//! Structural cycle tracing for incomplete editor graphs.
use crate::{Diagnostic, Graph, Node};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    Input,
    After,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CycleEdge {
    pub source: String,
    pub target: String,
    pub kind: EdgeKind,
    /// Zero-based slot in the target's inputs or after list.
    pub index: usize,
}

/// Return one directed cycle, or an empty path for an acyclic graph.
/// Resolve references, but leave operation arity and types to validation.
pub fn cycle_path(graph: &Graph) -> Result<Vec<CycleEdge>, Diagnostic> {
    let Dependencies {
        ids,
        mut pending,
        consumers,
        mut ready,
    } = dependencies(graph, |_| Ok(()))?;
    let nodes = &graph.nodes;
    while let Some(i) = ready.pop() {
        for &target in &consumers[i] {
            pending[target] -= 1;
            if pending[target] == 0 {
                ready.push(target);
            }
        }
    }
    Ok(unresolved_cycle(nodes, &ids, &pending))
}

pub(crate) struct Dependencies<'a> {
    pub ids: BTreeMap<&'a str, usize>,
    pub pending: Vec<usize>,
    pub consumers: Vec<Vec<usize>>,
    pub ready: Vec<usize>,
}

// Share the validation order and count every occurrence of a source separately.
pub(crate) fn dependencies(
    graph: &Graph,
    check: impl Fn(&Node) -> Result<(), Diagnostic>,
) -> Result<Dependencies<'_>, Diagnostic> {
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
        check(node)?;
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
    Ok(Dependencies {
        ids,
        pending,
        consumers,
        ready,
    })
}

/// After Kahn elimination, every remaining node has a remaining predecessor.
/// Start in ID order, tracing inputs before ordering edges. Discard the tail
/// of blocked consumers and reverse the walk so the first source is exactly
/// the repeated node used in the validator's CYCLE diagnostic.
pub(crate) fn unresolved_cycle(
    nodes: &[Node],
    ids: &BTreeMap<&str, usize>,
    pending: &[usize],
) -> Vec<CycleEdge> {
    let Some(&start) = ids.values().find(|&&i| pending[i] != 0) else {
        return Vec::new();
    };
    let mut target = start;
    let mut seen = vec![usize::MAX; nodes.len()];
    let mut walk = Vec::new();
    while seen[target] == usize::MAX {
        seen[target] = walk.len();
        let node = &nodes[target];
        let (slot, source) = node
            .inputs
            .iter()
            .chain(&node.after)
            .enumerate()
            .map(|(slot, id)| (slot, ids[id.as_str()]))
            .find(|&(_, source)| pending[source] != 0)
            .expect("pending edge has an unresolved predecessor");
        walk.push((source, target, slot));
        target = source;
    }
    walk[seen[target]..]
        .iter()
        .rev()
        .map(|&(source, target, slot)| {
            let inputs = nodes[target].inputs.len();
            let (kind, index) = if slot < inputs {
                (EdgeKind::Input, slot)
            } else {
                (EdgeKind::After, slot - inputs)
            };
            CycleEdge {
                source: nodes[source].id.clone(),
                target: nodes[target].id.clone(),
                kind,
                index,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Op, Value};

    fn node(id: &str, inputs: &[&str], after: &[&str]) -> Node {
        Node {
            id: id.into(),
            label: String::new(),
            op: Op::Constant(Value::Number(0.0)),
            inputs: inputs.iter().map(|s| s.to_string()).collect(),
            after: after.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn forward_path_omits_blocked_consumers_and_preserves_slots() {
        let graph = Graph {
            nodes: vec![
                node("c", &["b"], &["c"]),
                node("b", &["ok"], &["ok", "日本"]),
                node("日本", &["ok", "c", "c"], &[]),
                node("ok", &[], &[]),
                node("a", &["日本"], &[]),
            ],
        };
        let edges = cycle_path(&graph).unwrap();
        assert_eq!(
            serde_json::to_value(edges).unwrap(),
            serde_json::json!([
                {"source":"日本","target":"b","kind":"after","index":1},
                {"source":"b","target":"c","kind":"input","index":0},
                {"source":"c","target":"日本","kind":"input","index":1}
            ])
        );
    }

    #[test]
    fn acyclic_repeated_edges_and_invalid_references() {
        let mut graph = Graph {
            nodes: vec![node("a", &["b", "b"], &["b"]), node("b", &[], &[])],
        };
        assert!(cycle_path(&graph).unwrap().is_empty());
        graph.nodes.pop();
        assert_eq!(
            cycle_path(&graph),
            Err(Diagnostic::new("UNKNOWN_NODE", "a"))
        );
        graph.nodes.push(node("a", &[], &[]));
        assert_eq!(
            cycle_path(&graph),
            Err(Diagnostic::new("DUPLICATE_ID", "a"))
        );
        graph.nodes[1].id = " ".into();
        assert_eq!(cycle_path(&graph), Err(Diagnostic::new("EMPTY_ID", " ")));
    }

    #[test]
    fn deep_blocked_chain_ends_in_a_self_loop() {
        let mut nodes: Vec<_> = (0..20_000)
            .map(|i| node(&i.to_string(), &[], &[&(i + 1).to_string()]))
            .collect();
        nodes.push(node("20000", &[], &["20000"]));
        let path = cycle_path(&Graph { nodes }).unwrap();
        assert_eq!(path.len(), 1);
        assert_eq!(path[0].source, "20000");
        assert_eq!(path[0].target, "20000");
    }
}
