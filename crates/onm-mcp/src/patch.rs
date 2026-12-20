//! Typed, in-memory graph edits. No path, file, or evaluation operations.
use onm_core::{Diagnostic, Graph, GraphRef, Node, Op, Project, Value, validate_project};
use serde::Deserialize;
use serde_json::{Value as Json, json};

const MAX_CHANGES: usize = 256;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    Add {
        node: Node,
    },
    Remove {
        id: String,
    },
    Connect {
        id: String,
        index: usize,
        source: String,
    },
    Disconnect {
        id: String,
        index: usize,
    },
    SetConstant {
        id: String,
        value: Value,
    },
    SetLabel {
        id: String,
        label: String,
    },
    SetAfter {
        id: String,
        after: Vec<String>,
    },
}

/// Apply the entire list to an isolated copy. Validate only the final graph so
/// a batch can temporarily disconnect a required input or refer to a later node.
pub fn patch(
    original: &Project,
    scope: Option<&GraphRef>,
    changes: &Json,
) -> Result<Project, Diagnostic> {
    let edits = changes
        .as_array()
        .filter(|items| !items.is_empty())
        .ok_or_else(|| Diagnostic::new("PATCH", "/changes"))?;
    if edits.len() > MAX_CHANGES {
        return Err(Diagnostic::new("LIMIT", "/changes"));
    }
    let mut project = original.clone();
    let graph = match scope {
        None => &mut project.graph,
        Some(key) => {
            &mut project
                .subgraphs
                .iter_mut()
                .find(|d| d.id == key.id && d.version == key.version)
                .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &key.id))?
                .graph
        }
    };
    for (i, item) in edits.iter().enumerate() {
        let invalid = || Diagnostic::new("PATCH", &format!("/changes/{i}"));
        if !item.is_object() || item.get("node").is_some_and(|v| !v.is_object()) {
            return Err(invalid());
        }
        let edit = Change::deserialize(item).map_err(|_| invalid())?;
        apply(graph, edit)?;
    }
    validate_project(&project)?;
    Ok(project)
}

fn apply(graph: &mut Graph, edit: Change) -> Result<(), Diagnostic> {
    let nodes = &mut graph.nodes;
    fn target<'a>(nodes: &'a mut [Node], id: &str) -> Result<&'a mut Node, Diagnostic> {
        nodes
            .iter_mut()
            .find(|node| node.id == id)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_NODE", id))
    }
    match edit {
        Change::Add { node } => {
            if nodes.iter().any(|n| n.id == node.id) {
                return Err(Diagnostic::new("DUPLICATE_ID", &node.id));
            }
            nodes.push(node);
        }
        Change::Remove { id } => {
            // Do not silently rewire consumers or shift their argument lists.
            let i = nodes
                .iter()
                .position(|n| n.id == id)
                .ok_or_else(|| Diagnostic::new("UNKNOWN_NODE", &id))?;
            nodes.remove(i);
        }
        Change::Connect { id, index, source } => {
            let inputs = &mut target(nodes, &id)?.inputs;
            if index == inputs.len() {
                inputs.push(source);
            } else {
                *inputs
                    .get_mut(index)
                    .ok_or_else(|| Diagnostic::new("INDEX", &id))? = source;
            }
        }
        Change::Disconnect { id, index } => {
            let inputs = &mut target(nodes, &id)?.inputs;
            if index >= inputs.len() {
                return Err(Diagnostic::new("INDEX", &id));
            }
            inputs.remove(index);
        }
        Change::SetConstant { id, value } => {
            let Op::Constant(current) = &mut target(nodes, &id)?.op else {
                return Err(Diagnostic::new("TYPE", &id));
            };
            *current = value;
        }
        Change::SetLabel { id, label } => target(nodes, &id)?.label = label,
        Change::SetAfter { id, after } => target(nodes, &id)?.after = after,
    }
    Ok(())
}

pub fn changes_schema() -> Json {
    let text = json!({"type":"string"});
    let id = json!({"type":"string","minLength":1});
    let ids = json!({"type":"array","items":id});
    let index = json!({"type":"integer","minimum":0});
    let value = json!({"oneOf":[text,{"type":"number"},{"type":"boolean"},
        {"type":"array","items":{"type":"number"}}]});
    let node = json!({
        "type":"object","required":["id","op"],"additionalProperties":false,
        "properties":{
            "id":id,"label":text,"inputs":ids,"after":ids,
            "op":{"description":"An ONM operation, for example add or {\"constant\":1}.",
                  "oneOf":[{"type":"string"},{"type":"object","minProperties":1,"maxProperties":1}]}
        }
    });
    let change = |name: &str, description: &str, mut properties: Json| {
        properties["op"] = json!({"const":name});
        let required = properties.as_object().unwrap().keys().collect::<Vec<_>>();
        json!({"type":"object","description":description,"additionalProperties":false,
               "required":required,"properties":properties})
    };
    json!({
        "type":"array","minItems":1,"maxItems":MAX_CHANGES,
        "description":"Apply edits in order to one graph and validate the entire result atomically.",
        "items":{"oneOf":[
            change("add","Append a new node with a unique ID.",json!({"node":node})),
            change("remove","Delete only this node. Rewire its consumers in the same batch.",json!({"id":id})),
            change("connect","Replace input at zero-based index, or append at the current input count.",json!({"id":id,"index":index,"source":id})),
            change("disconnect","Remove the input at zero-based index and shift later inputs left.",json!({"id":id,"index":index})),
            change("set_constant","Replace a constant's typed value.",json!({"id":id,"value":value})),
            change("set_label","Set the label without changing the node ID.",json!({"id":id,"label":text})),
            change("set_after","Replace the completion prerequisites.",json!({"id":id,"after":ids}))
        ]}
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn original() -> Project {
        Project::read(br#"{
            "schema_version":2,
            "graph":{"nodes":[
                {"id":"n","op":{"constant":1}},
                {"id":"view","op":"display","inputs":["n"]}
            ]},
            "layout":{"n":{"x":12}},
            "subgraphs":[
                {"id":"s","version":1,"output":"n","graph":{"nodes":[{"id":"n","op":{"constant":11}}]}},
                {"id":"s","version":2,"output":"n","graph":{"nodes":[{"id":"n","op":{"constant":22}}]}}
            ]
        }"#).unwrap()
    }

    #[test]
    fn ordered_batch_validates_final_state_only() {
        let input = original();
        let out = patch(
            &input,
            None,
            &json!([
                {"op":"set_label","id":"view","label":"測定値"},
                {"op":"disconnect","id":"view","index":0},
                {"op":"remove","id":"n"},
                {"op":"add","node":{"id":"x","op":{"constant":1}}},
                {"op":"add","node":{"id":"y","op":{"constant":2}}},
                {"op":"connect","id":"view","index":0,"source":"x"},
                {"op":"connect","id":"view","index":0,"source":"y"},
                {"op":"set_after","id":"view","after":["x"]},
                {"op":"set_constant","id":"y","value":[1,2,3]}
            ]),
        )
        .unwrap();
        assert_eq!(input, original());
        assert_eq!(out.layout, input.layout);
        assert_eq!(out.schema_version, 2);
        let view = &out.graph.nodes[0];
        assert_eq!(view.label, "測定値");
        assert_eq!(view.inputs, ["y"]);
        assert_eq!(view.after, ["x"]);
        assert_eq!(
            out.graph.nodes[2].op,
            Op::Constant(Value::Array(vec![1.0, 2.0, 3.0]))
        );
    }

    #[test]
    fn invalid_batches_never_mutate_the_source() {
        let input = original();
        for (edit, code) in [
            (json!({"op":"set_constant","id":"view","value":4}), "TYPE"),
            (
                json!({"op":"add","node":{"id":"n","op":"display"}}),
                "DUPLICATE_ID",
            ),
            (json!({"op":"remove","id":"n"}), "UNKNOWN_NODE"),
            (
                json!({"op":"connect","id":"view","index":99,"source":"x"}),
                "INDEX",
            ),
            (json!({"op":"disconnect","id":"view","index":0}), "ARITY"),
            (json!({"op":"set_after","id":"n","after":["view"]}), "CYCLE"),
            (json!({"op":"remove","id":"view","unknown":true}), "PATCH"),
            (
                json!({"op":"add","node":{"id":"z","op":"display","oops":1}}),
                "PATCH",
            ),
            (json!({"op":"run"}), "PATCH"),
        ] {
            let batch = json!([{"op":"set_label","id":"n","label":"changed"},edit]);
            assert_eq!(patch(&input, None, &batch).unwrap_err().code, code);
            assert_eq!(input, original());
        }
        assert_eq!(patch(&input, None, &json!([])).unwrap_err().code, "PATCH");
        let large = Json::Array(vec![Json::Null; MAX_CHANGES + 1]);
        assert_eq!(patch(&input, None, &large).unwrap_err().code, "LIMIT");
    }

    #[test]
    fn scope_is_exact_and_checks_subgraph_outputs() {
        let input = original();
        let mut scope = input.subgraphs[1].key();
        let changes = json!([{"op":"set_constant","id":"n","value":"新"}]);
        let out = patch(&input, Some(&scope), &changes).unwrap();
        assert_eq!(input.graph, out.graph);
        assert_eq!(input.subgraphs[0], out.subgraphs[0]);
        assert_eq!(
            out.subgraphs[1].graph.nodes[0].op,
            Op::Constant(Value::Text("新".to_string()))
        );
        let remove = json!([{"op":"remove","id":"n"}]);
        assert_eq!(
            patch(&input, Some(&scope), &remove).unwrap_err().code,
            "OUTPUT"
        );
        scope.version = 3;
        assert_eq!(
            patch(&input, Some(&scope), &changes).unwrap_err().code,
            "UNKNOWN_GRAPH"
        );
    }

    #[test]
    fn published_schema_requires_all_arguments_and_limits_batches() {
        let schema = changes_schema();
        assert_eq!(schema["maxItems"], MAX_CHANGES);
        let variants = schema["items"]["oneOf"].as_array().unwrap();
        assert_eq!(variants.len(), 7);
        for shape in variants {
            assert_eq!(shape["additionalProperties"], false);
            assert!(shape["properties"]["op"]["const"].is_string());
            assert_eq!(
                shape["properties"].as_object().unwrap().len(),
                shape["required"].as_array().unwrap().len()
            );
        }
    }
}
