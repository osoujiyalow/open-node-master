#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    process::{self, Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Project(PathBuf);

impl Project {
    fn save(data: &[u8]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = env::temp_dir().join(format!(
            "onm-{}-{} 日本語.onm",
            process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = fs::File::create_new(&path).expect("create temporary project");
        file.write_all(data).expect("save project");
        Self(path)
    }

    fn graph(nodes: Value) -> Self {
        let doc = json!({"schema_version":1,"graph":{"nodes":nodes},"layout":{}});
        Self::save(&serde_json::to_vec(&doc).unwrap())
    }

    fn invoke(&self, args: &[&str]) -> Output {
        cli().args(args).arg(&self.0).output().unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_onm-cli"))
}

fn success(output: &Output) {
    assert!(output.status.success(), "{output:?}");
}

fn diagnostic(output: &Output, code: &str) {
    assert!(!output.status.success(), "{output:?}");
    let message = std::str::from_utf8(&output.stderr).unwrap();
    assert!(
        message
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|s| s == code),
        "expected {code} in {message}"
    );
}

#[test]
fn committed_japanese_text_selects_saved_case_in_both_locales() {
    // CLI input is the text after IME composition, not a sequence of keystrokes.
    let project = Project::graph(json!([
        {"id":"out","op":"display","inputs":["choose"],"label":"結果 / Result"},
        {"id":"choose","op":{"case":{"arms":{"運転中":"計測 ON 🟢"},"default":"停止"}},"inputs":["mode"]},
        {"id":"mode","op":"concat","inputs":["state","suffix"]},
        {"id":"state","op":{"constant":"運転"}},
        {"id":"suffix","op":{"constant":"中"}}
    ]));
    let original = fs::read(&project.0).unwrap();
    for (lang, jobs) in [("ja", "1"), ("en", "4")] {
        let output = project.invoke(&["--lang", lang, "--jobs", jobs, "run"]);
        success(&output);
        assert_eq!(
            serde_json::from_slice::<Value>(&output.stdout).unwrap(),
            json!({"out":"計測 ON 🟢"})
        );
        let timing = std::str::from_utf8(&output.stderr).unwrap();
        let label = if lang == "ja" {
            "経過時間"
        } else {
            "Elapsed time"
        };
        assert!(timing.contains(label) && timing.contains(" ns"), "{timing}");
        assert_eq!(fs::read(&project.0).unwrap(), original);
    }
}

#[test]
fn case_matches_committed_text_without_implicit_unicode_normalization() {
    for (input, expected) in [("が", "ja"), ("Start", "en"), ("か\u{3099}", "other")] {
        let project = Project::graph(json!([
            {"id":"input","op":{"constant":input}},
            {"id":"choice","op":{"case":{"arms":{"が":"ja","Start":"en"},"default":"other"}},"inputs":["input"]},
            {"id":"out","op":"display","inputs":["choice"]}
        ]));
        let output = project.invoke(&["run"]);
        success(&output);
        assert_eq!(
            serde_json::from_slice::<Value>(&output.stdout).unwrap(),
            json!({"out":expected})
        );
    }
}

#[test]
fn mixed_values_preserve_unicode_units_and_display_ids() {
    let project = Project::graph(json!([
        {"id":"text","op":{"constant":"Aあ😀"}},
        {"id":"chars","op":"length","inputs":["text"]},
        {"id":"bytes","op":"byte_length","inputs":["text"]},
        {"id":"compare","op":"greater","inputs":["bytes","chars"]},
        {"id":"n","op":"display","label":"長さ","inputs":["chars"]},
        {"id":"b","op":"display","label":"長さ","inputs":["bytes"]},
        {"id":"flag","op":"display","inputs":["compare"]}
    ]));
    let output = project.invoke(&["run"]);
    success(&output);
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result.as_object().unwrap().len(), 3);
    assert_eq!(result["n"].as_f64(), Some(3.0));
    assert_eq!(result["b"].as_f64(), Some(8.0));
    assert_eq!(result["flag"], true);
}

#[test]
fn check_never_executes_division_and_run_reports_localized_errors() {
    let project = Project::graph(json!([
        {"id":"one","op":{"constant":1}},
        {"id":"zero","op":{"constant":0}},
        {"id":"divide","op":"divide","inputs":["one","zero"]},
        {"id":"out","op":"display","inputs":["divide"]}
    ]));
    success(&project.invoke(&["check"]));
    let ja = project.invoke(&["--lang", "ja", "run"]);
    let en = project.invoke(&["--lang", "en", "run"]);
    for output in [&ja, &en] {
        diagnostic(output, "DIV_ZERO");
        assert!(output.stdout.is_empty());
    }
    assert!(std::str::from_utf8(&ja.stderr).unwrap().contains("ゼロ"));
    assert!(std::str::from_utf8(&en.stderr).unwrap().contains("zero"));
}

#[test]
fn malformed_projects_report_distinct_decode_errors() {
    let cases: &[(&[u8], &str)] = &[
        (b"\xFF", "UTF8"),
        (b"{", "JSON"),
        (
            br#"{"schema_version":99,"graph":{"nodes":[]},"layout":{}}"#,
            "VERSION",
        ),
    ];
    for (bytes, code) in cases {
        diagnostic(&Project::save(bytes).invoke(&["check"]), code);
    }
}

#[test]
fn both_commands_reject_mixed_addition_and_dependency_cycles() {
    let bad_type = Project::graph(json!([
        {"id":"value","op":{"constant":1}},
        {"id":"unit","op":{"constant":"V"}},
        {"id":"sum","op":"add","inputs":["value","unit"]}
    ]));
    let cycle = Project::graph(json!([
        {"id":"a","op":{"constant":1},"after":["b"]},
        {"id":"b","op":{"constant":2},"after":["a"]}
    ]));
    for command in ["check", "run"] {
        diagnostic(&bad_type.invoke(&[command]), "TYPE");
        diagnostic(&cycle.invoke(&[command]), "CYCLE");
    }
}

#[test]
fn invalid_worker_counts_and_locale_fail_on_a_valid_graph() {
    let project = Project::graph(json!([
        {"id":"a","op":{"constant":1}},
        {"id":"out","op":"display","inputs":["a"]}
    ]));
    success(&project.invoke(&["--jobs", "64", "check"]));
    for option in [
        ["--jobs", "0"],
        ["--jobs", "65"],
        ["--jobs", "abc"],
        ["--lang", "xx"],
    ] {
        let output = project.invoke(&[option[0], option[1], "check"]);
        diagnostic(
            &output,
            if option[0] == "--jobs" {
                "JOBS"
            } else {
                "ARGUMENT"
            },
        );
    }
}

#[test]
fn search_matches_both_names_and_stable_id_across_locales() {
    for (lang, query) in [
        ("en", "加算"),
        ("ja", "Add"),
        ("en", "NUM-002"),
        ("ja", "加"),
    ] {
        let output = cli()
            .args(["--lang", lang, "search", query])
            .output()
            .unwrap();
        success(&output);
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        assert!(
            stdout.lines().any(|line| line.contains("NUM-002")
                && line.contains("加算")
                && line.contains("Add")),
            "{query}: {stdout}"
        );
    }
}
