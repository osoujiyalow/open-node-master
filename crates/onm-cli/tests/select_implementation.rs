//! SUB-005. Resolve the most specific lossless implementation without running it.
#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    fs,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

fn key(version: u32) -> Value {
    json!({"id": "計測", "version": version})
}

fn invoke(lang: &str, candidates: Value, inputs: Value) -> Output {
    let selection = json!({"candidates":candidates,"inputs":inputs});
    invoke_raw(lang, serde_json::to_vec(&selection).unwrap())
}

fn invoke_raw(lang: &str, query: Vec<u8>) -> Output {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onm-select-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let project = dir.join("実装 一覧.onm");
    let request = dir.join("選択 条件.json");
    // F64 uses the canonical "number" spelling. Version 3 is another
    // exact i32 implementation, eligible only when explicitly listed.
    let definitions = [
        json!({"scalar":"i32"}),
        json!("number"),
        json!({"scalar":"i32"}),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, ty)| {
        json!({
            "id":"計測", "version":i+1, "output":"arg",
            "graph":{"nodes":[{"id":"arg","op":{"param":{"index":0,"ty":ty}}}]}
        })
    })
    .collect::<Vec<_>>();
    let doc = json!({"schema_version":2,"graph":{"nodes":[]},"subgraphs":definitions,"layout":{}});
    let bytes = serde_json::to_vec(&doc).unwrap();
    fs::write(&project, &bytes).unwrap();
    fs::write(&request, &query).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .current_dir(&dir)
        .args(["--lang", lang, "select-implementation"])
        .arg(&project)
        .arg(&request)
        .output()
        .unwrap();
    assert_eq!(fs::read(&project).unwrap(), bytes);
    assert_eq!(fs::read(&request).unwrap(), query);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
    fs::remove_dir_all(dir).unwrap();
    output
}

fn chosen(lang: &str, candidates: Value, inputs: Value, expected: u32) {
    let out = invoke(lang, candidates, inputs);
    assert!(out.status.success(), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&out.stdout).unwrap(),
        key(expected)
    );
}

fn rejected(lang: &str, candidates: Value, inputs: Value, code: &str) -> String {
    let out = invoke(lang, candidates, inputs);
    assert!(!out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    let diagnostic = String::from_utf8(out.stderr).unwrap();
    assert!(
        !diagnostic.trim().is_empty() && diagnostic.contains(code),
        "{diagnostic}"
    );
    diagnostic
}

#[test]
fn exact_wins_and_equal_promotions_are_ambiguous_in_both_orders() {
    let mut messages = Vec::new();
    for lang in ["ja", "en"] {
        for candidates in [json!([key(1), key(2)]), json!([key(2), key(1)])] {
            chosen(lang, candidates.clone(), json!([{"scalar":"i32"}]), 1);
            chosen(lang, candidates.clone(), json!(["number"]), 2);
            messages.push(rejected(
                lang,
                candidates.clone(),
                json!([{"scalar":"i16"}]),
                "AMBIGUOUS_IMPLEMENTATION",
            ));
            rejected(lang, candidates, json!(["text"]), "NO_IMPLEMENTATION");
        }
    }
    assert_ne!(messages[0], messages[2]);
}

#[test]
fn permits_only_lossless_promotions_and_matching_arity() {
    chosen("en", json!([key(1)]), json!([{"scalar":"i16"}]), 1);
    chosen("ja", json!([key(2)]), json!([{"scalar":"i32"}]), 2);
    for inputs in [
        json!([{"scalar":"i64"}]),
        json!([]),
        json!(["number", "number"]),
    ] {
        rejected("en", json!([key(2)]), inputs, "NO_IMPLEMENTATION");
    }
}

#[test]
fn explicit_candidate_set_never_falls_back_to_other_versions() {
    let inputs = json!([{"scalar":"i32"}]);
    rejected("ja", json!([]), inputs.clone(), "NO_IMPLEMENTATION");
    rejected(
        "en",
        json!([key(1), key(3)]),
        inputs.clone(),
        "AMBIGUOUS_IMPLEMENTATION",
    );
    rejected(
        "ja",
        json!([key(1), key(99)]),
        inputs.clone(),
        "UNKNOWN_GRAPH",
    );
    chosen("en", json!([key(1), key(1)]), inputs, 1);
}

#[test]
fn rejects_duplicate_json_keys_in_the_request_and_in_nested_references() {
    for raw in [
        r#"{"candidates":[],"candidates":[{"id":"計測","version":2}],"inputs":["number"]}"#,
        r#"{"candidates":[{"id":"計測","version":1,"version":2}],"inputs":["number"]}"#,
    ] {
        let out = invoke_raw("ja", raw.as_bytes().to_vec());
        assert!(!out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert!(String::from_utf8(out.stderr).unwrap().contains("JSON"));
    }
}

#[test]
fn reject_invalid_parameter_types_before_matching() {
    for (ty, code) in [
        (json!({"scalar":"f64"}), "TYPE"),
        (json!({"number":null}), "JSON"),
        (json!({"tensor":{"dtype":"i32","rank":0}}), "SHAPE"),
    ] {
        rejected("en", json!([key(1)]), json!([ty]), code);
    }
}
