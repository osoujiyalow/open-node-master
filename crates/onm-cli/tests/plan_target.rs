//! IDE-003. Changing targets plans a graph without evaluating any node.
#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    fs,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

fn invoke(lang: &str, target: &str, document: &Value) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onm-plan-target-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("計画 版.onm");
    let bytes = serde_json::to_vec(document).unwrap();
    fs::write(&file, &bytes).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .current_dir(&dir)
        .args(["--lang", lang, "plan-target", target])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(fs::read(&file).unwrap(), bytes);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
    output
}

fn plan(lang: &str, target: &str, document: &Value) -> Value {
    let output = invoke(lang, target, document);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["target"], target);
    result
}

fn acquisition() -> Value {
    let mut doc: Value =
        serde_json::from_str(include_str!("../../../examples/daq/synchronized.onm")).unwrap();
    let nodes = doc["graph"]["nodes"].as_array_mut().unwrap();
    nodes.truncate(2);
    nodes[0]["id"] = json!("n3");
    nodes[1]["inputs"] = json!(["n3"]);
    doc
}

#[test]
fn switching_targets_reports_n3_and_rebuilds_the_plan_without_running() {
    let doc = acquisition();
    for lang in ["ja", "en"] {
        let compute = plan(lang, "compute", &doc);
        assert_eq!(compute["graphs"], json!([]));
        assert_eq!(
            compute["unsupported"],
            json!([{"scope": null, "id": "n3", "operation": "acquire"}])
        );
        let mock = plan(lang, "mock", &doc);
        assert_eq!(mock["unsupported"], json!([]));
        assert_eq!(
            mock["graphs"],
            json!([{"scope": null, "levels": [["n3"], ["wave0"]]}])
        );
        assert_eq!(plan(lang, "compute", &doc), compute);
    }
}

#[test]
fn all_unsupported_inputs_are_reported_without_partial_schedules() {
    let doc: Value =
        serde_json::from_str(include_str!("../../../examples/daq/synchronized.onm")).unwrap();
    let report = plan("ja", "compute", &doc);
    let entries = report["unsupported"].as_array().unwrap();
    assert_eq!(entries.len(), 2);
    for id in ["source0", "source1"] {
        assert!(entries.contains(&json!({"scope":null,"id":id,"operation":"acquire"})));
    }
    assert_eq!(report["graphs"], json!([]));
}

#[test]
fn pure_versioned_subgraph_is_scheduled_even_when_evaluation_would_divide_by_zero() {
    let key = json!({"id":"測定", "version":2});
    let doc = json!({
        "schema_version":2,
        "graph":{"nodes":[
            {"id":"invoke","op":{"call":key}},
            {"id":"out","op":"display","inputs":["invoke"]}
        ]},
        "subgraphs":[{
            "id":"測定","version":2,"output":"ratio",
            "graph":{"nodes":[
                {"id":"one","op":{"constant":1}},
                {"id":"zero","op":{"constant":0},"after":["one"]},
                {"id":"ratio","op":"divide","inputs":["one","zero"]}
            ]}
        }],
        "layout":{}
    });
    for target in ["compute", "mock"] {
        let report = plan("en", target, &doc);
        assert_eq!(report["unsupported"], json!([]));
        let graphs = report["graphs"].as_array().unwrap();
        assert_eq!(graphs.len(), 2);
        assert!(graphs.contains(&json!({"scope":null,"levels":[["invoke"],["out"]]})));
        assert!(graphs.contains(&json!({"scope":key,"levels":[["one"],["zero"],["ratio"]]})));
    }
}

#[test]
fn bad_targets_and_dangling_inputs_produce_diagnostics_only() {
    let valid = acquisition();
    let broken = json!({
        "schema_version":2,
        "graph":{"nodes":[{"id":"out","op":"display","inputs":["missing"]}]},
        "subgraphs":[], "layout":{}
    });
    let mut diagnostics = Vec::new();
    for lang in ["ja", "en"] {
        for (target, doc) in [("unknown", &valid), ("compute", &broken), ("mock", &broken)] {
            let output = invoke(lang, target, doc);
            assert!(!output.status.success(), "{output:?}");
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(!output.stderr.is_empty(), "{output:?}");
            if target == "unknown" {
                diagnostics.push(String::from_utf8(output.stderr).unwrap());
            }
        }
    }
    assert_ne!(diagnostics[0], diagnostics[1]);
}
