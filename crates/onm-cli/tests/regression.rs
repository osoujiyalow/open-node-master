#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(bytes: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .args(["regression", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn strict_request_and_zero_based_differences() {
    let example = include_str!("../../../examples/regression.json");
    let output = run(example.as_bytes());
    assert!(output.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
        serde_json::json!({"passed":false,"differences":[{"index":1,"reference":100.0,"measured":103.0,"reason":"tolerance"}]})
    );
    for invalid in [
        example.replace("0.01", "-1"),
        example.replace("0.01", "-1e-400"),
        example.replace("103", "1e-400"),
        example.replacen('{', r#"{"absolute":1,"#, 1),
        example.replacen('{', r#"{"extra":0,"#, 1),
        example.replace("103", "null"),
        "[[],[],0,0]".to_owned(),
        example.replace("[102, 103, 1]", &format!("[{}0]", "0,".repeat(50000))),
    ] {
        let output = run(invalid.as_bytes());
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}
