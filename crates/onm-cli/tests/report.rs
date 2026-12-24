#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(bytes: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .args(["report", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn report_preserves_units_missing_values_and_verdicts() {
    let example = include_str!("../../../examples/report.json");
    let output = run(example.as_bytes());
    assert!(output.status.success());
    let runs: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(runs[0]["run_id"], "試験A");
    assert_eq!(
        runs[0]["measurements"][0],
        serde_json::json!({
            "metric":"duration","unit":"ms","valid":2,"missing":1,"mean":3.0
        })
    );
    assert_eq!(runs[0]["passed"], true);
    assert_eq!(runs[1]["passed"], false);
    assert!(runs[1]["measurements"][0]["mean"].is_null());
    for invalid in [
        example.replace("true", "1"),
        example.replace("null", "false"),
        example.replace("null", "1e-400"),
        example.replacen('{', r#"{"profiles":[],"#, 1),
        example.replacen('{', r#"{"extra":0,"#, 1),
        r#"{"profiles":[["a","m","u",[]]],"tests":[]}"#.to_string(),
        r#"{"profiles":[],"tests":[["a","x",true]]}"#.to_string(),
    ] {
        let output = run(invalid.as_bytes());
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}
