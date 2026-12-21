//! Typed, in-memory graph edits. No path, file, or evaluation operations.
use onm_core::{Diagnostic, Graph, GraphRef, Node, Op, Project, Value, validate_project};
use serde::Deserialize;
use serde_json::{Map, Value as Json, json};
use std::collections::BTreeMap;

const MAX_CHANGES: usize = 256;
// Keep integer coordinates exact across the editor's JSON/Number boundary.
const MAX_COORD: f64 = 9_007_199_254_740_991.0;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    Add {
        node: Node,
    },
    Move {
        id: String,
        dx: f64,
        dy: f64,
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
    // GraphRef serializes in the editor's JSON.stringify({id,version}) order.
    let key = scope.map_or_else(|| "main".to_owned(), |key| json!(key).to_string());
    for (i, item) in edits.iter().enumerate() {
        let invalid = || Diagnostic::new("PATCH", &format!("/changes/{i}"));
        if !item.is_object() || item.get("node").is_some_and(|v| !v.is_object()) {
            return Err(invalid());
        }
        let edit = Change::deserialize(item).map_err(|_| invalid())?;
        apply(graph, &mut project.layout, &key, edit)?;
    }
    // A v1 source can gain v2 operations through a batch. Upgrade only the
    // candidate so preview and undo both preserve the original document.
    match validate_project(&project) {
        Err(e) if project.schema_version == 1 && e.code == "VERSION" => {
            project.schema_version = 2;
            validate_project(&project)?;
        }
        other => {
            other?;
        }
    }
    Ok(project)
}

type Layout = BTreeMap<String, Json>;

fn entries<'a>(
    layout: &'a mut Layout,
    field: &str,
    key: &str,
) -> Option<&'a mut Map<String, Json>> {
    layout.get_mut(field)?.get_mut(key)?.as_object_mut()
}

fn shifted(current: &Json, delta: f64, id: &str) -> Result<Json, Diagnostic> {
    let start = current
        .as_f64()
        .ok_or_else(|| Diagnostic::new("PATCH", id))?;
    let end = start + delta;
    for v in [start, delta, end] {
        if !v.is_finite() {
            return Err(Diagnostic::new("NON_FINITE", id));
        }
        if v.abs() > MAX_COORD {
            return Err(Diagnostic::new("NUM_RANGE", id));
        }
    }
    if delta == 0.0 {
        return Ok(current.clone());
    }
    if end == start {
        return Err(Diagnostic::new("INEXACT", id));
    }
    Ok(if end.fract() == 0.0 {
        json!(end as i64)
    } else {
        json!(end)
    })
}

fn apply(
    graph: &mut Graph,
    layout: &mut Layout,
    key: &str,
    edit: Change,
) -> Result<(), Diagnostic> {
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
        Change::Move { id, dx, dy } => {
            target(nodes, &id)?;
            // Automatic placement depends on the view. Only offset an explicit position.
            let pos = entries(layout, "onm3", key)
                .and_then(|positions| positions.get_mut(&id))
                .filter(|pos| pos.is_object())
                .ok_or_else(|| Diagnostic::new("PATCH", &id))?;
            let x = shifted(&pos["x"], dx, &id)?;
            let y = shifted(&pos["y"], dy, &id)?;
            pos["x"] = x;
            pos["y"] = y;
        }
        Change::Remove { id } => {
            // Do not silently rewire consumers or shift their argument lists.
            let i = nodes
                .iter()
                .position(|n| n.id == id)
                .ok_or_else(|| Diagnostic::new("UNKNOWN_NODE", &id))?;
            nodes.remove(i);
            if let Some(positions) = entries(layout, "onm3", key) {
                positions.remove(&id);
            }
            if let Some(routes) = entries(layout, "wireRoutes", key) {
                routes.retain(|edge, _| {
                    match serde_json::from_str::<(String, String, usize)>(edge) {
                        Ok((from, to, _)) => from != id && to != id,
                        Err(_) => true, // Preserve unrecognized extension data.
                    }
                });
            }
        }
        Change::Connect { id, index, source } => {
            let inputs = &mut target(nodes, &id)?.inputs;
            if index == inputs.len() {
                inputs.push(source);
            } else {
                let old = inputs
                    .get_mut(index)
                    .ok_or_else(|| Diagnostic::new("INDEX", &id))?;
                if *old != source {
                    if let Some(routes) = entries(layout, "wireRoutes", key) {
                        routes.remove(&json!([*old, id, index]).to_string());
                    }
                    *old = source;
                }
            }
        }
        Change::Disconnect { id, index } => {
            let inputs = &mut target(nodes, &id)?.inputs;
            if index >= inputs.len() {
                return Err(Diagnostic::new("INDEX", &id));
            }
            if let Some(routes) = entries(layout, "wireRoutes", key) {
                // Routes identify an input by its position, even for repeated sources.
                for (i, source) in inputs.iter().enumerate().skip(index) {
                    if let Some(points) = routes.remove(&json!([source, id, i]).to_string()) {
                        if i > index {
                            routes.insert(json!([source, id, i - 1]).to_string(), points);
                        }
                    }
                }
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
    let delta = json!({"type":"number","minimum":-MAX_COORD,"maximum":MAX_COORD});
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
            change("move","Offset a node's saved x and y coordinates. Requires an explicit layout position.",json!({"id":id,"dx":delta,"dy":delta})),
            change("remove","Delete the node, its position and related routes. Rewire its consumers in the same batch.",json!({"id":id})),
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

    fn placed() -> Project {
        let mut p = original();
        p.layout.insert(
            "onm3".into(),
            json!({
                "main":{"n":{"x":2,"y":3,"note":"配置"},"view":{"x":270,"y":7}},
                "{\"id\":\"s\",\"version\":1}":{"n":{"x":1,"y":0}},
                "{\"id\":\"s\",\"version\":2}":{"n":{"x":2,"y":0}}
            }),
        );
        p.layout.insert(
            "wireRoutes".into(),
            json!({
                "main":{"[\"n\",\"view\",0]":[{"x":6,"y":4}],"extension":42},
                "other":{"[\"n\",\"view\",0]":[{"x":3,"y":1}]}
            }),
        );
        p
    }

    #[test]
    fn move_only_offsets_the_requested_position_and_round_trips() {
        let input = placed();
        let edits = json!([{"op":"move","id":"n","dx":5,"dy":-1}]);
        let out = patch(&input, None, &edits).unwrap();
        let mut expected = input.clone();
        expected.layout.get_mut("onm3").unwrap()["main"]["n"] = json!({"x":7,"y":2,"note":"配置"});
        assert_eq!(out, expected);
        assert_eq!(
            Project::read(&out.to_v2_bytes().unwrap()).unwrap(),
            expected
        );
        assert_eq!(input, placed());
    }

    #[test]
    fn move_distinguishes_versions_and_preserves_fractional_coordinates() {
        let input = placed();
        let scope = input.subgraphs[1].key();
        let out = patch(
            &input,
            Some(&scope),
            &json!([
                {"op":"move","id":"n","dx":-0.25,"dy":0.125},
                {"op":"move","id":"n","dx":1,"dy":0}
            ]),
        )
        .unwrap();
        let mut expected = input.clone();
        expected.layout.get_mut("onm3").unwrap()[r#"{"id":"s","version":2}"#]["n"] =
            json!({"x":2.75,"y":0.125});
        assert_eq!(out, expected);
    }

    #[test]
    fn invalid_coordinates_and_unknown_nodes_abort_whole_batch() {
        let input = placed();
        for (edit, code) in [
            (
                json!({"op":"move","id":"absent","dx":1,"dy":0}),
                "UNKNOWN_NODE",
            ),
            (json!({"op":"move","id":"n","dx":1,"dy":null}), "PATCH"),
            (json!({"op":"move","id":"n","dx":1,"dy":1e100}), "NUM_RANGE"),
            (
                json!({"op":"move","id":"n","dx":MAX_COORD,"dy":0}),
                "NUM_RANGE",
            ),
            (json!({"op":"move","id":"n","dx":1e-30,"dy":0}), "INEXACT"),
        ] {
            let batch = json!([{"op":"move","id":"view","dx":2,"dy":1}, edit]);
            assert_eq!(patch(&input, None, &batch).unwrap_err().code, code);
            assert_eq!(input, placed());
        }
        let edits = json!([{"op":"move","id":"n","dx":1,"dy":0}]);
        assert_eq!(patch(&original(), None, &edits).unwrap_err().code, "PATCH");
        let mut missing_y = input;
        missing_y.layout.get_mut("onm3").unwrap()["main"]["n"] = json!({"x":1});
        assert_eq!(patch(&missing_y, None, &edits).unwrap_err().code, "PATCH");
        for delta in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(
                shifted(&json!(0), delta, "n").unwrap_err().code,
                "NON_FINITE"
            );
        }
    }

    #[test]
    fn removal_prunes_only_related_layout_in_the_current_scope() {
        let input = placed();
        let out = patch(
            &input,
            None,
            &json!([
                {"op":"remove","id":"n"},
                {"op":"add","node":{"id":"n","op":{"constant":2}}}
            ]),
        )
        .unwrap();
        let mut expected = input.layout;
        expected.get_mut("onm3").unwrap()["main"]
            .as_object_mut()
            .unwrap()
            .remove("n");
        expected.get_mut("wireRoutes").unwrap()["main"] = json!({"extension":42});
        assert_eq!(out.layout, expected);
    }

    #[test]
    fn rewiring_does_not_reuse_old_routes() {
        let input = placed();
        for edits in [
            json!([{"op":"add","node":{"id":"x","op":{"constant":2}}},
                   {"op":"connect","id":"view","index":0,"source":"x"}]),
            json!([{"op":"disconnect","id":"view","index":0},
                   {"op":"connect","id":"view","index":0,"source":"n"}]),
        ] {
            let out = patch(&input, None, &edits).unwrap();
            assert_eq!(out.layout["wireRoutes"]["main"], json!({"extension":42}));
        }
    }

    #[test]
    fn disconnect_shifts_routes_of_repeated_sources() {
        let mut input = placed();
        input.graph.nodes[1].op = Op::Add;
        input.graph.nodes[1].inputs.push("n".into());
        let second = json!([{"x":72, "y":-9}]);
        input.layout.get_mut("wireRoutes").unwrap()["main"][r#"["n","view",1]"#] = second.clone();
        let out = patch(
            &input,
            None,
            &json!([
                {"op":"disconnect","id":"view","index":0},
                {"op":"connect","id":"view","index":1,"source":"n"}
            ]),
        )
        .unwrap();
        assert_eq!(out.graph, input.graph);
        let routes = &out.layout["wireRoutes"]["main"];
        assert_eq!(routes[r#"["n","view",0]"#], second);
        assert!(routes.get(r#"["n","view",1]"#).is_none());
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
        assert_eq!(variants.len(), 8);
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
