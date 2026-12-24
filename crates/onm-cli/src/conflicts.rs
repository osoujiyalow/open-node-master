//! IDE-010. Read-only three-way comparison of graph definitions and nodes.
use super::semantic::{nodes, operation};
use onm_core::{Diagnostic, Graph, GraphRef, Project};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn limit() -> Diagnostic {
    Diagnostic::new("LIMIT", "")
}

#[derive(Default)]
struct Conflicts {
    entries: Vec<Value>,
    bytes: usize,
}

impl Conflicts {
    fn push(&mut self, entry: Value) -> Result<(), Diagnostic> {
        // A single long graph ID may be repeated in thousands of edits. Bound
        // the accumulated output as we go, before constructing the next row.
        let size = serde_json::to_vec(&entry).map_err(|_| limit())?.len();
        self.bytes = self.bytes.saturating_add(size + 1);
        if self.entries.len() >= 65_536 || self.bytes >= 4 * super::LIMIT {
            return Err(limit());
        }
        self.entries.push(entry);
        Ok(())
    }

    fn edit(
        &mut self,
        graph: Option<&GraphRef>,
        node: Option<&str>,
        field: &str,
    ) -> Result<(), Diagnostic> {
        self.push(json!({"kind":"edit","graph":graph,"node":node,"field":field}))
    }
}

#[derive(PartialEq)]
struct Fields<'a> {
    op: Vec<u8>,
    inputs: &'a [String],
    after: &'a [String],
    label: &'a str,
}

type NodeMap<'a> = BTreeMap<&'a str, Fields<'a>>;

fn index(graph: &Graph) -> Result<NodeMap<'_>, Diagnostic> {
    nodes(Some(graph))?
        .into_iter()
        .map(|(id, node)| {
            Ok((
                id,
                Fields {
                    op: operation(node)?,
                    inputs: &node.inputs,
                    after: &node.after,
                    label: &node.label,
                },
            ))
        })
        .collect()
}

fn clash<T: PartialEq>(base: &T, local: &T, external: &T) -> bool {
    local != external && base != local && base != external
}

fn compare_nodes(
    out: &mut Conflicts,
    graph: Option<&GraphRef>,
    a: &NodeMap<'_>,
    b: &NodeMap<'_>,
    c: &NodeMap<'_>,
) -> Result<(), Diagnostic> {
    let ids: BTreeSet<_> = a.keys().chain(b.keys()).chain(c.keys()).copied().collect();
    for id in ids {
        match (a.get(id), b.get(id), c.get(id)) {
            (Some(base), Some(local), Some(external)) => {
                for (field, conflict) in [
                    ("op", clash(&base.op, &local.op, &external.op)),
                    (
                        "inputs",
                        clash(&base.inputs, &local.inputs, &external.inputs),
                    ),
                    ("after", clash(&base.after, &local.after, &external.after)),
                    ("label", clash(&base.label, &local.label, &external.label)),
                ] {
                    if conflict {
                        out.edit(graph, Some(id), field)?;
                    }
                }
            }
            (base, local, external) if clash(&base, &local, &external) => {
                out.edit(graph, Some(id), "node")?;
            }
            _ => {}
        }
    }
    Ok(())
}

#[derive(PartialEq)]
struct Body<'a> {
    nodes: NodeMap<'a>,
    output: &'a str,
    exports: &'a [String],
    stop: &'a Option<String>,
}

// Resolve one version in one document. A repeated identical definition does
// not need user input. Only keep the first body and one candidate in memory.
fn resolve<'a>(
    out: &mut Conflicts,
    graph: &GraphRef,
    project: &'a Project,
    source: &str,
    candidates: &[usize],
) -> Result<Option<Body<'a>>, Diagnostic> {
    let mut first = None;
    let mut ambiguous = false;
    for &i in candidates {
        let d = &project.subgraphs[i];
        let body = Body {
            nodes: index(&d.graph)?,
            output: &d.output,
            exports: &d.exports,
            stop: &d.stop,
        };
        if let Some(previous) = &first {
            ambiguous |= previous != &body;
        } else {
            first = Some(body);
        }
    }
    if ambiguous {
        out.push(
            json!({"kind":"reference","graph":graph,"source":source,"candidates":candidates}),
        )?;
    }
    Ok(first)
}

pub(crate) fn detect(
    base: &Project,
    local: &Project,
    external: &Project,
) -> Result<Vec<Value>, Diagnostic> {
    let mut groups = BTreeMap::<GraphRef, [Vec<usize>; 3]>::new();
    for (side, doc) in [base, local, external].into_iter().enumerate() {
        let count = doc
            .subgraphs
            .iter()
            .try_fold(doc.graph.nodes.len(), |n, d| {
                n.checked_add(d.graph.nodes.len())
            });
        if doc.subgraphs.len() > 256 || count.is_none_or(|n| n > 65_536) {
            return Err(limit());
        }
        for (i, d) in doc.subgraphs.iter().enumerate() {
            if d.id.trim().is_empty() {
                return Err(Diagnostic::new("EMPTY_ID", &d.id));
            }
            groups.entry(d.key()).or_default()[side].push(i);
        }
    }
    let mut out = Conflicts::default();
    compare_nodes(
        &mut out,
        None,
        &index(&base.graph)?,
        &index(&local.graph)?,
        &index(&external.graph)?,
    )?;
    for (graph, [a, b, c]) in groups {
        let prior = out.entries.len();
        let a = resolve(&mut out, &graph, base, "base", &a)?;
        let b = resolve(&mut out, &graph, local, "local", &b)?;
        let c = resolve(&mut out, &graph, external, "external", &c)?;
        if out.entries.len() != prior {
            continue; // No edit can be assigned to a particular candidate.
        }
        match (a, b, c) {
            (Some(a), Some(b), Some(c)) => {
                for (field, conflict) in [
                    ("output", clash(&a.output, &b.output, &c.output)),
                    ("exports", clash(&a.exports, &b.exports, &c.exports)),
                    ("stop", clash(&a.stop, &b.stop, &c.stop)),
                ] {
                    if conflict {
                        out.edit(Some(&graph), None, field)?;
                    }
                }
                compare_nodes(&mut out, Some(&graph), &a.nodes, &b.nodes, &c.nodes)?;
            }
            (a, b, c) if clash(&a, &b, &c) => out.edit(Some(&graph), None, "graph")?,
            _ => {}
        }
    }
    Ok(out.entries)
}
