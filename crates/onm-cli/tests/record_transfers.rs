//! DBG-010: record actual input receipts and replay them without the source project.
#![forbid(unsafe_code)]
#![cfg(not(target_family = "wasm"))]

use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct Files(PathBuf);

impl Files {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("onm-transfers-{test}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn project(&self) -> PathBuf {
        self.0.join("測定 計画.onm")
    }
    fn trace(&self) -> PathBuf {
        self.0.join("経路 01.json")
    }
    fn record(&self, doc: Value, id: &str) -> Output {
        fs::write(self.project(), doc.to_string()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_onm-cli"))
            .arg("run-record-transfers")
            .arg(self.project())
            .arg(id)
            .arg(self.trace())
            .output()
            .unwrap()
    }
    fn replay(&self) -> Value {
        let result = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
            .arg("replay-transfers")
            .arg(self.trace())
            .arg("2")
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        serde_json::from_slice(&result.stdout).unwrap()
    }
    fn read(&self) -> Value {
        serde_json::from_slice(&fs::read(self.trace()).unwrap()).unwrap()
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture() -> Value {
    let reference = json!({"id":"計測","version":2});
    json!({
        "schema_version":2, "layout":{},
        "graph":{"nodes":[
            {"id":"seed","op":{"constant":123}},
            {"id":"order","op":{"constant":"private payload"}},
            {"id":"first","op":{"call":reference},"inputs":["seed"],"after":["order"]},
            {"id":"second","op":{"call":reference},"inputs":["first"]},
            {"id":"out","op":"display","inputs":["second"]}
        ]},
        "subgraphs":[{"id":"計測","version":2,"output":"double","graph":{"nodes":[
            {"id":"x","op":{"param":{"index":0,"ty":"number"}}},
            {"id":"double","op":"add","inputs":["x","x"]}
        ]}}]
    })
}

#[test]
fn repeated_calls_record_each_port_but_not_order_links_or_values() {
    let files = Files::new("complete");
    let result = files.record(fixture(), "試行 A");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let trace = files.read();
    assert_eq!(trace["run_id"], "試行 A");
    assert_eq!(trace["incomplete"], false);
    assert_eq!(trace.as_object().unwrap().len(), 3);
    assert!(!trace.to_string().contains("private payload"));
    let events = trace["events"].as_array().unwrap();
    assert_eq!(events.len(), 7);
    let mut frames = BTreeSet::new();
    let mut main = Vec::new();
    let mut stamps = Vec::new();
    for e in events {
        assert!(e.as_object().unwrap().keys().all(|key| matches!(
            key.as_str(),
            "at_ns" | "frame" | "graph" | "source" | "target" | "index"
        )));
        stamps.push(e["at_ns"].as_u64().unwrap());
        let frame = e["frame"].as_u64().unwrap();
        let source = e["source"].as_str().unwrap();
        let target = e["target"].as_str().unwrap();
        let index = e["index"].as_u64().unwrap();
        if e["graph"].is_null() {
            main.push((source, target, index));
        } else {
            assert_eq!(e["graph"], json!({"id":"計測","version":2}));
            assert_eq!((source, target), ("x", "double"));
            assert!(frames.insert((frame, index)));
        }
    }
    assert_eq!(
        main,
        [
            ("seed", "first", 0),
            ("first", "second", 0),
            ("second", "out", 0)
        ]
    );
    assert!(stamps.is_sorted());
    let ids = frames
        .iter()
        .map(|(frame, _)| *frame)
        .collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), 2);
    for frame in ids {
        assert!(frames.contains(&(frame, 0)) && frames.contains(&(frame, 1)));
    }

    fs::remove_file(files.project()).unwrap();
    let replay = files.replay();
    assert_eq!(replay["incomplete"], false);
    assert_eq!(replay["run_id"], trace["run_id"]);
    let expected: Vec<_> = stamps.iter().map(|t| (t - stamps[0]) / 2).collect();
    assert_eq!(replay["at_ns"], json!(expected));
    let counts = replay["counts"].as_array().unwrap();
    assert_eq!(counts.len(), 5);
    for index in 0..2 {
        assert!(counts.contains(&json!({
            "graph":{"id":"計測","version":2},"source":"x","target":"double",
            "index":index,"count":2
        })));
    }
}

#[test]
fn failure_keeps_only_delivered_inputs_and_marks_incomplete() {
    let files = Files::new("failure");
    let project = json!({"schema_version":2,"layout":{},"subgraphs":[],"graph":{"nodes":[
        {"id":"zero","op":{"constant":0}},
        {"id":"bad","op":"divide","inputs":["zero","zero"]},
        {"id":"never","op":"display","inputs":["bad"]}
    ]}});
    let result = files.record(project, "失敗");
    assert!(!result.status.success() && result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("DIV_ZERO"));
    let trace = files.read();
    assert_eq!(trace["incomplete"], true);
    let events = trace["events"].as_array().unwrap();
    assert_eq!(events.len(), 2);
    for (i, e) in events.iter().enumerate() {
        assert_eq!(e["source"], "zero");
        assert_eq!(e["target"], "bad");
        assert_eq!(e["index"], i);
    }
    let replay = files.replay();
    assert_eq!(replay["incomplete"], true);
    assert_eq!(replay["counts"].as_array().unwrap().len(), 2);
}

#[test]
fn invalid_requests_publish_nothing_and_existing_files_are_protected() {
    let files = Files::new("reject");
    for id in ["", " \t"] {
        let result = files.record(fixture(), id);
        assert!(!result.status.success() && result.stdout.is_empty());
        assert!(!files.trace().exists());
    }
    let mut invalid = fixture();
    invalid["graph"]["nodes"][2]["inputs"] = json!(["missing"]);
    let result = files.record(invalid, "invalid");
    assert!(!result.status.success() && result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("UNKNOWN_NODE"));
    assert!(!files.trace().exists());
    fs::write(files.trace(), b"keep these bytes").unwrap();
    let result = files.record(fixture(), "existing");
    assert!(!result.status.success() && result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("EXISTS"));
    assert_eq!(fs::read(files.trace()).unwrap(), b"keep these bytes");
}

#[test]
fn successful_empty_project_writes_an_empty_complete_trace() {
    let files = Files::new("empty");
    let result = files.record(
        json!({"schema_version":2,"graph":{"nodes":[]},"layout":{},"subgraphs":[]}),
        "試行 \"空\"",
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        files.read(),
        json!({"run_id":"試行 \"空\"","events":[],"incomplete":false})
    );
    let replay = files.replay();
    assert_eq!(replay["counts"], json!([]));
    assert_eq!(replay["at_ns"], json!([]));
    assert_eq!(replay["incomplete"], false);
}

#[test]
fn missing_parent_is_detected_before_graph_validation() {
    let files = Files::new("missing-directory");
    let invalid = json!({"schema_version":2,"subgraphs":[],"layout":{},"graph":{"nodes":[{"id":"x","op":"display","inputs":["missing"]}]}});
    fs::write(files.project(), invalid.to_string()).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("run-record-transfers")
        .arg(files.project())
        .arg("trial")
        .arg(files.0.join("missing/out.json"))
        .output()
        .unwrap();
    assert!(!result.status.success());
    let message = String::from_utf8(result.stderr).unwrap();
    assert!(
        message.contains("[IO]") && !message.contains("UNKNOWN_NODE"),
        "{message}"
    );
}
