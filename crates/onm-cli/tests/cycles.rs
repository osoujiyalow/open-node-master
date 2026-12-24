use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn paths_are_scoped_and_inspection_never_evaluates() {
    let doc = json!({"schema_version":2,"graph":{"nodes":[
        {"id":"a","op":"display","inputs":["b"]},
        {"id":"b","op":{"constant":1},"after":["a"]}
    ]},"subgraphs":[{"id":"計測","version":3,"output":"a","graph":{"nodes":[
        {"id":"a","op":"display","inputs":["a"]}
    ]}}],"layout":{}});
    let mut child = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("editor-cycles")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(doc.to_string().as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        json!([
            {"graph":null,"edges":[{"source":"a","target":"b","kind":"after","index":0},
                                   {"source":"b","target":"a","kind":"input","index":0}]},
            {"graph":{"id":"計測","version":3},"edges":[{"source":"a","target":"a","kind":"input","index":0}]}
        ])
    );
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/early_exit.onm");
    let result = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("cycles")
        .arg(root)
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), "[]");
}
