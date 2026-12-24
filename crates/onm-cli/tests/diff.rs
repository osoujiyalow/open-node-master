//! IDE-009: match stable graph and node IDs separately from visual placement.
#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    fs,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

fn invoke(old: &Value, new: &Value) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onm-diff-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let a = dir.join("旧 版.onm");
    let b = dir.join("新 版.onm");
    let left = serde_json::to_vec_pretty(old).unwrap();
    let right = serde_json::to_vec(new).unwrap();
    fs::write(&a, &left).unwrap();
    fs::write(&b, &right).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("diff")
        .arg(&a)
        .arg(&b)
        .output()
        .unwrap();
    assert_eq!(fs::read(&a).unwrap(), left);
    assert_eq!(fs::read(&b).unwrap(), right);
    fs::remove_dir_all(dir).unwrap();
    output
}

fn diff(old: &Value, new: &Value) -> Value {
    let output = invoke(old, new);
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn project() -> Value {
    json!({
        "schema_version": 2,
        "graph": {"nodes": [
            {"id":"n1", "op":{"constant":2}},
            {"id":"n2", "op":{"constant":5}},
            {"id":"測定😀", "op":"subtract", "inputs":["n1","n2"]}
        ]},
        "subgraphs": [],
        "layout": {"onm3":{"main":{"n1":{"x":10,"y":0}}}}
    })
}

fn definition(version: u32) -> Value {
    json!({
        "id":"測定", "version":version, "output":"n1",
        "graph":{"nodes":[
            {"id":"n1", "op":{"constant":10}},
            {"id":"n2", "op":{"constant":20}}
        ]}
    })
}

#[test]
fn move_is_one_layout_change_and_no_semantic_change() {
    let old = project();
    let mut new = old.clone();
    new["layout"]["onm3"]["main"]["n1"]["x"] = json!(20);
    let report = diff(&old, &new);
    assert_eq!(report["semantic"], json!([]));
    assert_eq!(
        report["layout"],
        json!([{
            "path":["onm3","main","n1"], "change":"modified",
            "before":{"x":10,"y":0}, "after":{"x":20,"y":0}
        }])
    );
}

#[test]
fn independent_node_and_definition_order_is_not_a_change() {
    let mut old = project();
    old["subgraphs"] = json!([definition(1), definition(2)]);
    let mut new = old.clone();
    new["graph"]["nodes"].as_array_mut().unwrap().swap(0, 1);
    new["subgraphs"].as_array_mut().unwrap().reverse();
    new["subgraphs"][0]["graph"]["nodes"]
        .as_array_mut()
        .unwrap()
        .reverse();
    let report = diff(&old, &new);
    assert_eq!(report["semantic"], json!([]));
    assert_eq!(report["layout"], json!([]));
}

#[test]
fn changes_to_a_node_and_unicode_ids_survive_in_both_directions() {
    let mut old = project();
    old["graph"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"が","op":{"constant":0}}));
    let mut new = old.clone();
    let nodes = &mut new["graph"]["nodes"];
    nodes[2]["inputs"] = json!(["n2", "n1"]);
    nodes[2]["op"] = json!("divide");
    nodes[2]["label"] = json!("比率 / ratio");
    nodes[2]["after"] = json!(["か\u{3099}"]);
    nodes[3]["id"] = json!("か\u{3099}");
    for (left, right, removed, added) in [
        (&old, &new, "が", "か\u{3099}"),
        (&new, &old, "か\u{3099}", "が"),
    ] {
        let report = diff(left, right);
        assert_eq!(report["layout"], json!([]));
        assert_eq!(report["semantic"].as_array().unwrap().len(), 1);
        let graph = &report["semantic"][0];
        assert_eq!(graph.get("graph"), Some(&Value::Null));
        assert_eq!(graph["change"], "modified");
        assert_eq!(graph["ports"], false);
        let entries = graph["nodes"].as_array().unwrap();
        assert_eq!(entries.len(), 3);
        let node = |id: &str| entries.iter().find(|n| n["id"] == id).unwrap();
        assert_eq!(node(removed)["change"], "removed");
        assert_eq!(node(added)["change"], "added");
        let changed = node("測定😀");
        assert_eq!(changed["change"], "modified");
        let mut fields: Vec<_> = changed["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f.as_str().unwrap())
            .collect();
        fields.sort_unstable();
        assert_eq!(fields, ["after", "inputs", "label", "op"]);
    }
}

#[test]
fn versioned_subgraphs_and_their_output_ports_have_independent_identity() {
    let mut old = project();
    old["subgraphs"] = json!([definition(1), definition(2), definition(3)]);
    let mut new = old.clone();
    new["subgraphs"][0]["output"] = json!("n2");
    new["subgraphs"][1]["graph"]["nodes"][0]["op"]["constant"] = json!(42);
    new["subgraphs"][2]["version"] = json!(4);
    let report = diff(&old, &new);
    let entries = report["semantic"].as_array().unwrap();
    assert_eq!(entries.len(), 4);
    let graph = |v: u32| {
        entries
            .iter()
            .find(|g| g["graph"] == json!({"id":"測定", "version":v}))
            .unwrap()
    };
    assert_eq!(graph(1)["change"], "modified");
    assert_eq!(graph(1)["ports"], true);
    assert_eq!(graph(1)["nodes"], json!([]));
    assert_eq!(graph(2)["ports"], false);
    assert_eq!(graph(2)["nodes"][0]["id"], "n1");
    assert_eq!(graph(2)["nodes"][0]["fields"], json!(["op"]));
    assert_eq!(graph(3)["change"], "removed");
    assert_eq!(graph(4)["change"], "added");
    assert_eq!(report["layout"], json!([]));
}

#[test]
fn duplicate_node_or_graph_identity_cannot_silently_overwrite_an_entry() {
    let original = project();
    let mut main = original.clone();
    main["graph"]["nodes"][1]["id"] = json!("n1");
    let mut defs = original.clone();
    defs["subgraphs"] = json!([definition(1), definition(1)]);
    let mut local = original.clone();
    local["subgraphs"] = json!([definition(1)]);
    local["subgraphs"][0]["graph"]["nodes"][1]["id"] = json!("n1");
    for invalid in [main, defs, local] {
        for output in [invoke(&invalid, &original), invoke(&original, &invalid)] {
            assert!(!output.status.success(), "{output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(!String::from_utf8(output.stderr).unwrap().trim().is_empty());
        }
    }
}

#[test]
fn first_and_last_placements_remain_per_node() {
    let mut placed = project();
    placed["layout"]["onm3"]["main"]["n2"] = json!({"x": 15, "y": 4});
    let mut empty = placed.clone();
    empty["layout"] = json!({});
    for (a, b, kind) in [(&empty, &placed, "added"), (&placed, &empty, "removed")] {
        let result = diff(a, b);
        assert_eq!(result["semantic"], json!([]));
        assert_eq!(result["layout"].as_array().unwrap().len(), 2);
        for (index, id) in ["n1", "n2"].into_iter().enumerate() {
            assert_eq!(result["layout"][index]["path"], json!(["onm3", "main", id]));
            assert_eq!(result["layout"][index]["change"], kind);
        }
    }
}

#[test]
fn coordinate_spelling_is_not_a_move() {
    let mut other = project();
    other["layout"]["onm3"]["main"]["n1"]["x"] = json!(10.0);
    assert_eq!(diff(&project(), &other)["layout"], json!([]));
}
