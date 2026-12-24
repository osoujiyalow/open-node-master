//! SUB-005. Persist only a validated binding and run the new v2 document.
#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

fn key(version: u32) -> Value {
    json!({"id":"計測","version":version})
}

fn project(dtype: &str) -> Value {
    let definition = |version: u32, ty: Value, op: &str| {
        json!({
            "id":"計測","version":version,"output":"answer","graph":{"nodes":[
                {"id":"x","op":{"param":{"index":0,"ty":ty}}},
                {"id":"y","op":{"param":{"index":1,"ty":ty}}},
                {"id":"answer","op":op,"inputs":["x","y"]}
            ]}
        })
    };
    let source = json!({"scalar":dtype});
    json!({
        "schema_version":2,
        "graph":{"nodes":[
            {"id":"a","op":{"constant":{"dtype":dtype,"value":"4"}}},
            {"id":"b","op":{"constant":{"dtype":dtype,"value":"8"}}},
            {"id":"total","op":"add","inputs":["a","b"]},
            {"id":"gate","op":{"constant":true}},
            {"id":"apply","label":"呼出 / Call","op":{"call":key(1)},
             "inputs":["total","a"],"after":["gate"]},
            {"id":"out","op":"display","inputs":["apply"]}
        ]},
        "subgraphs":[
            definition(1, source.clone(), "subtract"),
            definition(2, json!({"scalar":"i32"}), "add"),
            definition(3, json!("number"), "add"),
            definition(4, source, "greater")
        ],
        "layout":{"panel":{"caption":"計測 / Measurement"}}
    })
}

fn bind(project: Value, candidates: Value, failure: Option<&str>) -> Option<(Value, Value)> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onm-bind-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("入力 元.onm");
    let request = dir.join("候補.json");
    let destination = dir.join("選択 後.onm");
    let input = serde_json::to_vec(&project).unwrap();
    let query = serde_json::to_vec(&candidates).unwrap();
    fs::write(&source, &input).unwrap();
    fs::write(&request, &query).unwrap();
    let invoke = || {
        Command::new(env!("CARGO_BIN_EXE_onm-cli"))
            .current_dir(&dir)
            .arg("bind-implementation")
            .arg(&source)
            .arg("apply")
            .arg(&request)
            .arg(&destination)
            .output()
            .unwrap()
    };
    let result = invoke();
    let output = if let Some(code) = failure {
        assert!(!result.status.success(), "{result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(code),
            "{result:?}"
        );
        assert!(!destination.exists());
        None
    } else {
        assert!(result.status.success(), "{result:?}");
        let bytes = fs::read(&destination).unwrap();
        let doc: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(doc["schema_version"], 2);
        assert_eq!(doc["layout"], project["layout"]);
        let run = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
            .arg("run")
            .arg(&destination)
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        // Use different bytes to detect even an otherwise identical overwrite.
        fs::write(&destination, b"existing").unwrap();
        assert!(!invoke().status.success());
        assert_eq!(fs::read(&destination).unwrap(), b"existing");
        Some((doc, serde_json::from_slice(&run.stdout).unwrap()))
    };
    assert_eq!(fs::read(&source).unwrap(), input);
    assert_eq!(fs::read(&request).unwrap(), query);
    fs::remove_dir_all(dir).unwrap();
    output
}

fn caller(doc: &Value, version: u32) -> &Value {
    let nodes = doc["graph"]["nodes"].as_array().unwrap();
    let call = nodes.iter().find(|n| n["id"] == "apply").unwrap();
    assert_eq!(call["op"], json!({"call":key(version)}));
    assert_eq!(call["label"], "呼出 / Call");
    assert_eq!(call["after"], json!(["gate"]));
    call
}

#[test]
fn infers_upstream_add_and_retargets_without_casts_on_exact_match() {
    let (doc, result) = bind(project("i32"), json!([key(3), key(2)]), None).unwrap();
    assert_eq!(caller(&doc, 2)["inputs"], json!(["total", "a"]));
    assert_eq!(doc["graph"]["nodes"].as_array().unwrap().len(), 6);
    assert_eq!(result, json!({"out":{"dtype":"i32","value":"16"}}));
}

#[test]
fn each_promoted_port_gets_an_exact_cast_and_the_saved_call_runs() {
    for (version, dtype) in [(2, "i32"), (3, "f64")] {
        let (doc, result) = bind(project("i16"), json!([key(version)]), None).unwrap();
        let inputs = caller(&doc, version)["inputs"].as_array().unwrap();
        assert_eq!(inputs.len(), 2);
        let nodes = doc["graph"]["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 8);
        for (id, source) in inputs.iter().zip(["total", "a"]) {
            let cast = nodes.iter().find(|n| n["id"] == *id).unwrap();
            assert_eq!(
                cast["op"],
                json!({"cast":{"dtype":dtype,"rounding":"exact"}})
            );
            assert_eq!(cast["inputs"], json!([source]));
        }
        if dtype == "f64" {
            assert_eq!(result, json!({"out":16.0}));
        } else {
            assert_eq!(result, json!({"out":{"dtype":"i32","value":"16"}}));
        }
    }
}

#[test]
fn selection_and_downstream_type_errors_leave_no_destination() {
    bind(
        project("i16"),
        json!([key(2), key(3)]),
        Some("AMBIGUOUS_IMPLEMENTATION"),
    );
    bind(project("i64"), json!([key(3)]), Some("NO_IMPLEMENTATION"));
    let mut doc = project("i16");
    let nodes = doc["graph"]["nodes"].as_array_mut().unwrap();
    nodes.push(json!({"id":"next","op":"add","inputs":["apply","a"]}));
    nodes[5]["inputs"] = json!(["next"]);
    // Version 4 matches the inputs, but returns a boolean into a numeric add.
    bind(doc, json!([key(4)]), Some("TYPE"));
}
