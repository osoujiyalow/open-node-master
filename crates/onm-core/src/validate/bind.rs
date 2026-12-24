use super::{plan_graph, prepare_library, select_implementation};
use crate::{Diagnostic, Graph, GraphRef, Node, Op, Project, Rounding, validate_project};
use std::collections::BTreeMap;

/// Infer supplied types independently of the old call target, then validate
/// the entire detached project, including consumers of the replacement.
pub fn bind_implementation(
    project: &Project,
    call_id: &str,
    candidates: &[GraphRef],
) -> Result<Project, Diagnostic> {
    if project.schema_version != 2 {
        return Err(Diagnostic::new("VERSION", "/schema_version"));
    }
    let nodes = &project.graph.nodes;
    let mut ids = BTreeMap::new();
    for (i, node) in nodes.iter().enumerate() {
        if node.id.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", &node.id));
        }
        if ids.insert(node.id.as_str(), i).is_some() {
            return Err(Diagnostic::new("DUPLICATE_ID", &node.id));
        }
    }
    let &index = ids
        .get(call_id)
        .ok_or_else(|| Diagnostic::new("UNKNOWN_NODE", call_id))?;
    let call = &nodes[index];
    if !matches!(call.op, Op::Call(_)) {
        return Err(Diagnostic::new("TYPE", call_id));
    }

    // A new cast ID must never accidentally satisfy a dangling wire.
    for node in nodes {
        if node
            .inputs
            .iter()
            .chain(&node.after)
            .any(|id| !ids.contains_key(id.as_str()))
        {
            return Err(Diagnostic::new("UNKNOWN_NODE", &node.id));
        }
    }
    let mut upstream = Graph { nodes: vec![] };
    let mut seen = vec![false; nodes.len()];
    let mut stack = vec![index];
    while let Some(i) = stack.pop() {
        for id in nodes[i].inputs.iter().chain(&nodes[i].after) {
            let source = ids[id.as_str()];
            if source == index {
                return Err(Diagnostic::new("CYCLE", call_id));
            }
            if !seen[source] {
                seen[source] = true;
                upstream.nodes.push(nodes[source].clone());
                stack.push(source);
            }
        }
    }

    let planner = prepare_library(&project.subgraphs)?;
    let (_, outputs) = plan_graph(&upstream, &planner.signatures, true)?;
    let inputs: Vec<_> = call.inputs.iter().map(|id| outputs[id.as_str()]).collect();
    let target = select_implementation(&project.subgraphs, candidates, &inputs)?;
    let params = &planner.signatures[&target].params;
    let mut updated = project.clone();
    let edited = &mut updated.graph.nodes;
    edited[index].op = Op::Call(target);
    let mut serial = 0;
    for (port, (actual, expected)) in inputs.iter().zip(params).enumerate() {
        if actual == expected {
            continue;
        }
        let dtype = expected
            .numeric()
            .map_err(|code| Diagnostic::new(code, call_id))?;
        let id = loop {
            serial += 1usize;
            let id = format!("onm_cast_{serial}");
            if !ids.contains_key(id.as_str()) {
                break id;
            }
        };
        edited[index].inputs[port] = id.clone();
        edited.push(Node {
            id,
            label: String::new(),
            op: Op::Cast {
                dtype,
                rounding: Rounding::Exact,
            },
            inputs: vec![call.inputs[port].clone()],
            after: vec![],
        });
    }
    validate_project(&updated)?;
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Type};

    fn draft() -> Project {
        Project::read(
            br#"{
            "schema_version":2, "layout":{"untouched":true},
            "graph":{"nodes":[
                {"id":"onm_cast_1","op":{"constant":12}},
                {"id":"x","op":{"cast":{"dtype":"i16"}},"inputs":["onm_cast_1"]},
                {"id":"c","op":{"call":{"id":"missing","version":1}},
                 "inputs":["x"],"after":["onm_cast_1"]},
                {"id":"out","op":"display","inputs":["c"]}
            ]},
            "subgraphs":[{"id":"identity","version":2,"output":"v","graph":{"nodes":[
                {"id":"v","op":{"param":{"index":0,"ty":{"scalar":"i32"}}}}
            ]}}]
        }"#,
        )
        .unwrap()
    }

    fn bind(p: &Project) -> Result<Project, Diagnostic> {
        bind_implementation(p, "c", &[p.subgraphs[0].key()])
    }

    #[test]
    fn promotes_upstream_type_without_requiring_a_valid_old_target() {
        let project = draft();
        let bound = bind(&project).unwrap();
        let nodes = &bound.graph.nodes;
        assert_eq!(nodes.len(), 5);
        assert_eq!(nodes[2].op, Op::Call(project.subgraphs[0].key()));
        assert_eq!(nodes[2].inputs, ["onm_cast_2"]);
        assert_eq!(nodes[2].after, project.graph.nodes[2].after);
        assert_eq!(nodes[3], project.graph.nodes[3]);
        assert_eq!(nodes[4].inputs, ["x"]);
        assert_eq!(
            nodes[4].op,
            Op::Cast {
                dtype: Kind::I32,
                rounding: Rounding::Exact
            }
        );
        assert_eq!(bound.layout, project.layout);
        assert_eq!(bind(&bound).unwrap(), bound);
        assert_eq!(project, draft());
    }

    #[test]
    fn rejects_invalid_dependencies_and_downstream_type_errors() {
        let mut p = draft();
        p.graph.nodes[1].after.push("c".into());
        assert_eq!(bind(&p).unwrap_err().code, "CYCLE");
        p.graph.nodes[1].after = vec!["x".into()];
        assert_eq!(bind(&p).unwrap_err().code, "CYCLE");
        p.graph.nodes[1].after.clear();
        p.graph.nodes[3].after.push("onm_cast_2".into());
        assert_eq!(bind(&p).unwrap_err().code, "UNKNOWN_NODE");
        p.graph.nodes[3].after.clear();
        p.graph.nodes[3].op = Op::Array;
        assert_eq!(bind(&p).unwrap_err().code, "TYPE");
        p.graph.nodes[3].id = "x".into();
        assert_eq!(bind(&p).unwrap_err().code, "DUPLICATE_ID");
    }

    #[test]
    fn exact_match_keeps_wires_and_requires_a_v2_main_call() {
        let mut p = draft();
        p.subgraphs[0].graph.nodes[0].op = Op::Param {
            index: 0,
            ty: Type::Scalar(Kind::I16),
            default: None,
        };
        let updated = bind(&p).unwrap();
        assert_eq!(updated.graph.nodes.len(), 4);
        assert_eq!(updated.graph.nodes[2].inputs, ["x"]);
        assert_eq!(bind_implementation(&p, "x", &[]).unwrap_err().code, "TYPE");
        p.schema_version = 1;
        assert_eq!(bind(&p).unwrap_err().code, "VERSION");
    }
}
