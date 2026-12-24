//! IDE-010: read-only three-way comparison of project edits and reference conflicts.
#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

fn conflicts(base: &Value, local: &Value, external: &Value) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onm-conflicts-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let paths = ["基準.onm", "手元 版.onm", "外部.onm"].map(|name| dir.join(name));
    let docs = [base, local, external].map(|doc| serde_json::to_vec(doc).unwrap());
    for (file, bytes) in paths.iter().zip(&docs) {
        fs::write(file, bytes).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("conflicts")
        .args(&paths)
        .output()
        .unwrap();
    for (file, bytes) in paths.iter().zip(docs) {
        assert_eq!(fs::read(file).unwrap(), bytes);
    }
    fs::remove_dir_all(dir).unwrap();
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn project() -> Value {
    json!({
        "schema_version": 2,
        "graph": {"nodes": [
            {"id":"n1","op":{"constant":10}},
            {"id":"n2","op":{"constant":1}},
            {"id":"演算","op":"subtract","inputs":["n1","n2"]}
        ]},
        "subgraphs": [],
        "layout": {"onm3":{"main":{"n1":{"x":10,"y":0}}}}
    })
}

fn definition(version: u32, value: u32) -> Value {
    json!({
        "id":"測定😀", "version":version, "output":"n1",
        "graph":{"nodes":[
            {"id":"n1", "op":{"constant":10}},
            {"id":"n2", "op":{"constant":value}},
            {"id":"n3", "op":{"constant":30}}
        ]}
    })
}

#[test]
fn same_field_with_distinct_changes_conflicts_once_but_equal_changes_do_not() {
    let base = project();
    let mut local = base.clone();
    let mut external = base.clone();
    local["graph"]["nodes"][1]["op"]["constant"] = json!(2);
    external["graph"]["nodes"][1]["op"]["constant"] = json!(3);
    let expected = json!([{"kind":"edit","graph":null,"node":"n2","field":"op"}]);
    assert_eq!(conflicts(&base, &local, &external), expected);
    assert_eq!(conflicts(&base, &external, &local), expected);
    assert_eq!(conflicts(&base, &local, &local), json!([]));
    assert_eq!(conflicts(&base, &base, &external), json!([]));
}

#[test]
fn different_fields_and_array_reordering_of_nodes_are_independent() {
    let base = project();
    let mut local = base.clone();
    let mut external = base.clone();
    local["graph"]["nodes"][2]["label"] = json!("か\u{3099}");
    external["graph"]["nodes"][2]["inputs"] = json!(["n2", "n1"]);
    local["graph"]["nodes"].as_array_mut().unwrap().reverse();
    assert_eq!(conflicts(&base, &local, &external), json!([]));
    external["graph"]["nodes"][2]["label"] = json!("が");
    assert_eq!(
        conflicts(&base, &local, &external),
        json!([{"kind":"edit","graph":null,"node":"演算","field":"label"}])
    );
    local["graph"]["nodes"][0]["inputs"] = json!(["n1", "n1"]);
    let result = conflicts(&base, &local, &external);
    let rows = result.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for field in ["inputs", "label"] {
        assert!(rows.contains(&json!({"kind":"edit","graph":null,"node":"演算","field":field})));
    }
}

#[test]
fn removing_versus_modifying_the_same_node_or_definition_is_a_conflict() {
    let mut base = project();
    base["subgraphs"] = json!([definition(1, 1)]);
    let mut local = base.clone();
    local["graph"]["nodes"].as_array_mut().unwrap().pop();
    local["subgraphs"] = json!([]);
    let mut external = base.clone();
    external["graph"]["nodes"][2]["label"] = json!("計測");
    external["subgraphs"][0]["output"] = json!("n2");
    for result in [
        conflicts(&base, &local, &external),
        conflicts(&base, &external, &local),
    ] {
        let rows = result.as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.contains(&json!({"kind":"edit","graph":null,"node":"演算","field":"node"})));
        assert!(rows.contains(&json!({
            "kind":"edit","graph":{"id":"測定😀","version":1},"node":null,"field":"graph"
        })));
    }
    assert_eq!(conflicts(&base, &local, &local), json!([]));
    assert_eq!(conflicts(&base, &local, &base), json!([]));
}

#[test]
fn ambiguous_definition_identifies_both_candidates_without_guessing_an_edit() {
    let mut base = project();
    base["subgraphs"] = json!([definition(1, 1), definition(2, 1)]);
    let mut ambiguous = base.clone();
    ambiguous["subgraphs"]
        .as_array_mut()
        .unwrap()
        .push(definition(1, 2));
    let mut changed = base.clone();
    changed["subgraphs"][0] = definition(1, 3);
    for (source, result) in [
        ("base", conflicts(&ambiguous, &base, &changed)),
        ("local", conflicts(&base, &ambiguous, &changed)),
        ("external", conflicts(&base, &changed, &ambiguous)),
    ] {
        assert_eq!(
            result,
            json!([{
                "kind":"reference","graph":{"id":"測定😀","version":1},
                "source":source,"candidates":[0,2]
            }])
        );
    }
}

#[test]
fn version_is_part_of_the_graph_identity_even_for_a_shared_node_id() {
    let mut base = project();
    base["subgraphs"] = json!([definition(1, 1), definition(2, 1)]);
    let mut local = base.clone();
    let mut external = base.clone();
    local["subgraphs"][0] = definition(1, 2);
    external["subgraphs"][1] = definition(2, 3);
    assert_eq!(conflicts(&base, &local, &external), json!([]));
    local["subgraphs"][1]["output"] = json!("n2");
    external["subgraphs"][1]["output"] = json!("n3");
    external["subgraphs"].as_array_mut().unwrap().reverse();
    assert_eq!(
        conflicts(&base, &local, &external),
        json!([{
            "kind":"edit","graph":{"id":"測定😀","version":2},"node":null,"field":"output"
        }])
    );
}

#[test]
fn movement_conflicts_only_on_the_same_coordinate() {
    let base = project();
    let mut local = base.clone();
    let mut external = base.clone();
    local["layout"]["onm3"]["main"]["n1"]["x"] = json!(20);
    external["layout"]["onm3"]["main"]["n1"]["y"] = json!(25);
    assert_eq!(conflicts(&base, &local, &external), json!([]));
    external["layout"]["onm3"]["main"]["n1"]["x"] = json!(20);
    assert_eq!(conflicts(&base, &local, &external), json!([]));
    external["layout"]["onm3"]["main"]["n1"]["x"] = json!(30);
    assert_eq!(
        conflicts(&base, &local, &external),
        json!([{
            "kind":"layout","path":["onm3","main","n1","x"]
        }])
    );
}

#[test]
fn coordinates_compare_by_value_and_deletion_keeps_the_node_path() {
    let base = project();
    let mut a = base.clone();
    let mut b = base.clone();
    a["layout"]["onm3"]["main"]["n1"]["x"] = json!(20);
    b["layout"]["onm3"]["main"]["n1"]["x"] = json!(20.0);
    assert_eq!(conflicts(&base, &a, &b), json!([]));
    a["layout"] = json!({});
    assert_eq!(
        conflicts(&base, &a, &b),
        json!([{"kind":"layout","path":["onm3","main","n1"]}])
    );
}

#[test]
fn repeated_equal_definitions_and_concurrent_additions() {
    let base = project();
    let mut a = base.clone();
    let mut b = base.clone();
    a["subgraphs"] = json!([definition(1, 2), definition(1, 2)]);
    b["subgraphs"] = json!([definition(1, 2)]);
    assert_eq!(conflicts(&base, &a, &b), json!([]));
    b["subgraphs"] = json!([definition(1, 3)]);
    let report = conflicts(&base, &a, &b);
    assert_eq!(report.as_array().unwrap().len(), 1);
    assert_eq!(report[0]["field"], "graph");
}
