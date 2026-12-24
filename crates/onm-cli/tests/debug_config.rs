//! Strict, user- and document-scoped debug settings on standard input.
#![forbid(unsafe_code)]
#![cfg(not(target_family = "wasm"))]

use serde_json::{Value, json};
use std::{
    io::{ErrorKind, Write},
    process::{Command, Output, Stdio},
};

const USER: &str = "操作者 A";
const DOCUMENT: &str = "測定 / ガ.onm";
const LIMIT: usize = 1024 * 1024;

fn invoke(user: &str, document: &str, bytes: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .args(["editor-debug-config", user, document])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(error) = child.stdin.take().unwrap().write_all(bytes) {
        // The reader may close the pipe immediately upon exceeding its bound.
        assert_eq!(error.kind(), ErrorKind::BrokenPipe);
    }
    child.wait_with_output().unwrap()
}

fn reject(user: &str, document: &str, bytes: &[u8]) {
    let result = invoke(user, document, bytes);
    assert!(!result.status.success(), "accepted {} bytes", bytes.len());
    assert!(result.stdout.is_empty(), "failed validation leaked output");
}

fn empty() -> Value {
    json!({"version":1,"user":USER,"document":DOCUMENT,"breaks":[],"probes":[]})
}

fn valid(bytes: &[u8]) {
    let result = invoke(USER, DOCUMENT, bytes);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.len() <= LIMIT);
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        serde_json::from_slice::<Value>(bytes).unwrap()
    );
}

#[test]
fn exact_unicode_and_graph_versions_round_trip_without_evaluating_conditions() {
    valid(empty().to_string().as_bytes());
    let mut settings = empty();
    let graph = json!({"id":"計測","version":1});
    settings["breaks"] = json!([
        {"graph":null,"id":"ガ","condition":"  未定義(引数) || <script> & \"text\"  "},
        {"graph":null,"id":"カ\u{3099}"},
        {"graph":null,"id":" ガ "},
        {"graph":graph,"id":"ガ","condition":"0 >= 1"},
        {"graph":{"id":"計測","version":2},"id":"ガ"},
        {"graph":{"id":"計測 ","version":1},"id":"ガ"}
    ]);
    settings["probes"] = json!([
        {"graph":null,"id":"ガ"},
        {"graph":graph,"id":"ガ"},
        {"graph":null,"id":"__proto__"}
    ]);
    valid(settings.to_string().as_bytes());
}

#[test]
fn user_and_document_must_match_exactly_and_be_nonblank() {
    let bytes = empty().to_string();
    for (user, document) in [
        ("操作者 a", DOCUMENT),
        ("操作者 A ", DOCUMENT),
        (USER, "測定 / カ\u{3099}.onm"),
        (USER, "測定 / ガ.onm "),
        (DOCUMENT, USER),
    ] {
        reject(user, document, bytes.as_bytes());
    }
    for blank in ["", " \t", "　"] {
        let mut settings = empty();
        settings["user"] = json!(blank);
        reject(blank, DOCUMENT, settings.to_string().as_bytes());
        let mut settings = empty();
        settings["document"] = json!(blank);
        reject(USER, blank, settings.to_string().as_bytes());
    }
}

#[test]
fn duplicate_targets_in_one_kind_are_not_disambiguated_by_a_condition() {
    for field in ["breaks", "probes"] {
        for graph in [Value::Null, json!({"id":"本体","version":2})] {
            let mut settings = empty();
            let entry = json!({"graph":graph,"id":"温度"});
            settings[field] = json!([entry, entry]);
            if field == "breaks" {
                settings[field][1]["condition"] = json!("0 > 3");
            }
            reject(USER, DOCUMENT, settings.to_string().as_bytes());
        }
    }
}

#[test]
fn missing_graph_invalid_identifiers_and_extra_payloads_are_rejected() {
    for field in ["breaks", "probes"] {
        for entry in [
            json!({"id":"n"}),
            json!({"graph":null}),
            json!({"graph":null,"id":""}),
            json!({"graph":null,"id":" \n"}),
            json!({"graph":null,"id":3}),
            json!({"graph":null,"id":"n","value":"private"}),
            json!({"graph":{"id":"　","version":1},"id":"n"}),
            json!({"graph":{"id":"g"},"id":"n"}),
            json!({"graph":{"id":"g","version":1,"extra":true},"id":"n"}),
            json!({"graph":["g",1],"id":"n"}),
            json!([null, "n"]),
        ] {
            let mut settings = empty();
            settings[field] = json!([entry]);
            reject(USER, DOCUMENT, settings.to_string().as_bytes());
        }
    }
    for (field, condition) in [
        ("breaks", Value::Null),
        ("breaks", json!(" \t　")),
        ("breaks", json!(false)),
        ("probes", json!("0 > 1")),
    ] {
        let mut settings = empty();
        settings[field] = json!([{"graph":null,"id":"n","condition":condition}]);
        reject(USER, DOCUMENT, settings.to_string().as_bytes());
    }
}

#[test]
fn only_version_one_objects_with_unique_keys_are_accepted() {
    for key in ["version", "user", "document", "breaks", "probes"] {
        let mut settings = empty();
        settings.as_object_mut().unwrap().remove(key);
        reject(USER, DOCUMENT, settings.to_string().as_bytes());
    }
    for (key, value) in [
        ("version", json!(2)),
        ("version", json!("1")),
        ("probes", Value::Null),
        ("breaks", json!({})),
        ("__proto__", json!({})),
        ("run", json!(true)),
    ] {
        let mut settings = empty();
        settings[key] = value;
        reject(USER, DOCUMENT, settings.to_string().as_bytes());
    }
    for raw in [
        r#"[1,"u","d",[],[]]"#,
        r#"{"version":1,"version":1,"user":"u","document":"d","breaks":[],"probes":[]}"#,
        r#"{"version":1,"user":"u","document":"d","breaks":[{"graph":null,"id":"n","\u0069d":"n"}],"probes":[]}"#,
        r#"{"version":1,"user":"u","document":"d","breaks":[],"probes":[{"graph":{"id":"g","id":"g","version":1},"id":"n"}]}"#,
    ] {
        reject("u", "d", raw.as_bytes());
    }
}

#[test]
fn limit_counts_original_input_bytes_including_trailing_whitespace() {
    let mut bytes = empty().to_string().into_bytes();
    bytes.resize(LIMIT, b' ');
    valid(&bytes);
    bytes.push(b' ');
    reject(USER, DOCUMENT, &bytes);
    // Multi-byte text exceeds the byte cap despite fitting in a character count.
    let mut settings = empty();
    settings["breaks"] = json!([{"graph":null,"id":"n","condition":"測".repeat(LIMIT/3)}]);
    let encoded = settings.to_string();
    assert!(encoded.len() > LIMIT && encoded.chars().count() < LIMIT);
    reject(USER, DOCUMENT, encoded.as_bytes());
}

#[test]
fn compact_limit_can_be_read_back_without_trimming() {
    let mut settings = empty();
    settings["probes"] = json!([{"graph":null,"id":""}]);
    let size = LIMIT - settings.to_string().len();
    settings["probes"][0]["id"] = json!("x".repeat(size));
    let result = invoke(USER, DOCUMENT, settings.to_string().as_bytes());
    assert!(result.status.success());
    assert_eq!(result.stdout.len(), LIMIT);
    valid(&result.stdout);
}
