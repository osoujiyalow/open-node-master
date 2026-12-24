//! IDE-009. Compare graph definitions without scheduling or executing drafts.
use onm_core::{Diagnostic, Graph, GraphRef, Node, Op, Project, Subgraph};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn definitions(p: &Project) -> Result<BTreeMap<GraphRef, &Subgraph>, Diagnostic> {
    let count = p.subgraphs.iter().try_fold(p.graph.nodes.len(), |n, d| {
        n.checked_add(d.graph.nodes.len())
    });
    if count.is_none_or(|n| n > 65_536) || p.subgraphs.len() > 256 {
        return Err(Diagnostic::new("LIMIT", ""));
    }
    let mut defs = BTreeMap::new();
    for d in &p.subgraphs {
        if d.id.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", &d.id));
        }
        if defs.insert(d.key(), d).is_some() {
            return Err(Diagnostic::new("DUPLICATE_GRAPH", &d.id));
        }
    }
    Ok(defs)
}

pub(super) fn nodes(graph: Option<&Graph>) -> Result<BTreeMap<&str, &Node>, Diagnostic> {
    let mut by_id = BTreeMap::new();
    if let Some(graph) = graph {
        for node in &graph.nodes {
            if node.id.trim().is_empty() {
                return Err(Diagnostic::new("EMPTY_ID", &node.id));
            }
            if by_id.insert(node.id.as_str(), node).is_some() {
                return Err(Diagnostic::new("DUPLICATE_ID", &node.id));
            }
        }
    }
    Ok(by_id)
}

// Comparing serialized operations also distinguishes -0.0 from +0.0 in
// constants, case arms and parameter defaults, unlike f64 equality.
pub(super) fn operation(n: &Node) -> Result<Vec<u8>, Diagnostic> {
    serde_json::to_vec(&n.op).map_err(|_| Diagnostic::new("JSON", &n.id))
}

fn compare_graph(
    graph: Option<&GraphRef>,
    old: Option<&Graph>,
    new: Option<&Graph>,
    mut ports: bool,
    out: &mut Vec<Value>,
) -> Result<(), Diagnostic> {
    let change = match (old, new) {
        (None, _) => "added",
        (_, None) => "removed",
        _ => "modified",
    };
    let before = nodes(old)?;
    let after = nodes(new)?;
    let mut changes = Vec::new();
    let ids: BTreeSet<_> = before.keys().chain(after.keys()).copied().collect();
    for id in ids {
        let a = before.get(id);
        let b = after.get(id);
        let mut fields = Vec::new();
        let kind = match (a, b) {
            (None, _) => "added",
            (_, None) => "removed",
            (Some(a), Some(b)) => {
                if operation(a)? != operation(b)? {
                    fields.push("op");
                }
                if a.inputs != b.inputs {
                    fields.push("inputs");
                }
                if a.after != b.after {
                    fields.push("after");
                }
                if a.label != b.label {
                    fields.push("label");
                }
                if fields.is_empty() {
                    continue;
                }
                "modified"
            }
        };
        // Formal argument order comes from Param.index, never node list order.
        if graph.is_some() && (kind != "modified" || fields.contains(&"op")) {
            ports |= a
                .into_iter()
                .chain(b)
                .any(|n| matches!(n.op, Op::Param { .. }));
        }
        changes.push(json!({"id":id, "change":kind, "fields":fields}));
    }
    if ports || !changes.is_empty() || change != "modified" {
        out.push(json!({"graph":graph, "change":change, "ports":ports, "nodes":changes}));
    }
    Ok(())
}

/// Main graph first, then exact (ID, version) pairs and node IDs in sorted order.
pub(crate) fn compare(old: &Project, new: &Project) -> Result<Vec<Value>, Diagnostic> {
    let before = definitions(old)?;
    let after = definitions(new)?;
    let mut out = Vec::new();
    compare_graph(None, Some(&old.graph), Some(&new.graph), false, &mut out)?;
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    for key in keys {
        let a = before.get(key);
        let b = after.get(key);
        let ports = match (a, b) {
            (Some(a), Some(b)) => {
                a.output != b.output || a.exports != b.exports || a.stop != b.stop
            }
            _ => true,
        };
        compare_graph(
            Some(key),
            a.map(|d| &d.graph),
            b.map(|d| &d.graph),
            ports,
            &mut out,
        )?;
    }
    Ok(out)
}
