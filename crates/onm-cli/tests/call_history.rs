#![forbid(unsafe_code)]
use std::{fs, process::Command};

#[test]
fn history_resolves_recorded_links_and_rejects_ambiguous_json() {
    let path = std::env::temp_dir().join(format!("onm-history-{}.json", std::process::id()));
    let invoke = |bytes: &str| {
        fs::write(&path, bytes).unwrap();
        Command::new(env!("CARGO_BIN_EXE_onm-cli"))
            .arg("call-history")
            .arg(&path)
            .output()
            .unwrap()
    };
    let result = invoke(include_str!("../../../examples/call_history.json"));
    assert!(result.status.success());
    let rows: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(rows[3]["parent"]["missing"], 99);
    assert_eq!(rows[3]["origin"]["known"], 2);
    assert_eq!(rows[2]["status"], "cancelled");
    for bad in [
        r#"[{"start":{"id":1}},{"end":{"id":1,"status":{"succeeded":null}}}]"#,
        r#"[{"start":{"id":1,"id":2}}]"#,
        r#"[{"start":[1,null,null,null]}]"#,
        r#"[{"start":{"id":2,"graph":["x",1]}}]"#,
        r#"[{"end":{"id":1,"status":"failed"}}]"#,
    ] {
        let result = invoke(bad);
        assert!(!result.status.success() && result.stdout.is_empty());
    }
    fs::remove_file(path).unwrap();
}
