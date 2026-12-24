//! Structural inspection only. Do not execute nodes or resolve hardware.
use onm_core::{
    Diagnostic, GraphRef, Project,
    cycle::{CycleEdge, cycle_path},
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
struct Path {
    graph: Option<GraphRef>,
    edges: Vec<CycleEdge>,
}

pub fn report(project: &Project) -> Result<(), Diagnostic> {
    let mut bodies = BTreeMap::new();
    for body in &project.subgraphs {
        if bodies
            .insert((&body.id, body.version), &body.graph)
            .is_some()
        {
            return Err(Diagnostic::new("DUPLICATE_GRAPH", &body.id));
        }
    }
    let main = std::iter::once((None, &project.graph));
    let mut paths = Vec::new();
    for (graph, body) in main.chain(bodies.into_iter().map(|((id, version), body)| {
        (
            Some(GraphRef {
                id: id.clone(),
                version,
            }),
            body,
        )
    })) {
        let edges = cycle_path(body).map_err(|mut issue| {
            if let Some(reference) = &graph {
                issue.node = format!("{} @{} · {}", reference.id, reference.version, issue.node);
            }
            issue
        })?;
        if !edges.is_empty() {
            paths.push(Path { graph, edges });
        }
    }
    let json = serde_json::to_string(&paths).map_err(|_| Diagnostic::new("JSON", "cycles"))?;
    if json.len() > super::LIMIT {
        return Err(Diagnostic::new("LIMIT", "cycles"));
    }
    println!("{json}");
    Ok(())
}
