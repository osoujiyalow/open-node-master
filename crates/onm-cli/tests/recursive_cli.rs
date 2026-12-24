//! SUB-009. Explicit recursive requests do not execute the project's main graph.
#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    fs,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

const PROJECT: &str = include_str!("../../../examples/factorial.onm");
const REQUEST: &str = include_str!("../../../examples/factorial.json");

fn invoke(lang: &str, project: &str, request: &str) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onm-recursive-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("再帰 定義.onm");
    let config = dir.join("呼出 条件.json");
    fs::write(&source, project).unwrap();
    fs::write(&config, request).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .current_dir(&dir)
        .args(["--lang", lang, "run-recursive"])
        .arg(&source)
        .arg(&config)
        .output()
        .unwrap();
    assert_eq!(fs::read_to_string(&source).unwrap(), project);
    assert_eq!(fs::read_to_string(&config).unwrap(), request);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
    fs::remove_dir_all(dir).unwrap();
    output
}

fn answer(lang: &str, project: &str, request: &str) -> f64 {
    let output = invoke(lang, project, request);
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn rejected(lang: &str, project: &str, request: &str, code: &str) -> String {
    let output = invoke(lang, project, request);
    assert!(!output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let diagnostic = String::from_utf8(output.stderr).unwrap();
    assert!(diagnostic.contains(code), "{diagnostic}");
    diagnostic
}

#[test]
fn sample_counts_the_initial_frame_and_returns_only_the_number() {
    let mut errors = Vec::new();
    for lang in ["ja", "en"] {
        assert_eq!(answer(lang, PROJECT, REQUEST), 6.0);
        let mut req: Value = serde_json::from_str(REQUEST).unwrap();
        req["limit"] = json!(3);
        errors.push(rejected(lang, PROJECT, &req.to_string(), "DEPTH"));
        req["args"] = json!([0]);
        req["limit"] = json!(1);
        assert_eq!(answer(lang, PROJECT, &req.to_string()), 1.0);
        req["limit"] = json!(0);
        rejected(lang, PROJECT, &req.to_string(), "ARGUMENT");
    }
    assert_ne!(errors[0], errors[1]);
}

#[test]
fn main_is_not_evaluated_and_v1_is_not_implicitly_migrated() {
    let mut project: Value = serde_json::from_str(PROJECT).unwrap();
    project["graph"]["nodes"] = json!([
        {"id":"zero","op":{"constant":0}},
        {"id":"bad","op":"divide","inputs":["zero","zero"]},
        {"id":"out","op":"display","inputs":["bad"]}
    ]);
    assert_eq!(answer("ja", &project.to_string(), REQUEST), 6.0);
    // Keep this legal in v1. Reject the schema before looking up roles.
    project["schema_version"] = json!(1);
    project["subgraphs"] = json!([]);
    rejected("en", &project.to_string(), REQUEST, "VERSION");
}

#[test]
fn strict_request_rejects_duplicate_keys_unknown_fields_and_invalid_references() {
    let valid: Value = serde_json::from_str(REQUEST).unwrap();
    let duplicate = valid.to_string().replacen('{', r#"{"limit":4,"#, 1);
    rejected("ja", PROJECT, &duplicate, "JSON");
    for (pointer, value) in [
        ("/limit", json!(-1)),
        ("/limit", json!(4294967296_u64)),
        ("/entry", json!("factorial")),
        ("/entry", json!(["factorial", 1])),
        ("/definitions/0/target", json!(["factorial", 1])),
        (
            "/definitions/0/key",
            json!({"id":"factorial","version":1,"extra":true}),
        ),
    ] {
        let mut req = valid.clone();
        *req.pointer_mut(pointer).unwrap() = value;
        rejected("en", PROJECT, &req.to_string(), "JSON");
    }
    for pointer in ["", "/definitions/0"] {
        let mut req = valid.clone();
        req.pointer_mut(pointer).unwrap()["other"] = json!(false);
        rejected("en", PROJECT, &req.to_string(), "JSON");
    }
    for pointer in ["/entry/version", "/definitions/0/target/version"] {
        let mut req = valid.clone();
        *req.pointer_mut(pointer).unwrap() = json!(99);
        rejected("ja", PROJECT, &req.to_string(), "UNKNOWN_GRAPH");
    }
}
