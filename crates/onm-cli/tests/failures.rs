#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    process::{self, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

fn failure(project: &Value, language: &str, browser: bool) -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_onm-cli"));
    cmd.args(["--lang", language, "--jobs", "4"]);
    let data = serde_json::to_vec(project).unwrap();
    let output = if browser {
        let mut child = cmd
            .arg("editor-run")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(&data).unwrap();
        child.wait_with_output().unwrap()
    } else {
        let path = env::temp_dir().join(format!(
            "onm11c-{}-{} 診断.onm",
            process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::File::create_new(&path)
            .unwrap()
            .write_all(&data)
            .unwrap();
        let result = cmd.arg("run").arg(&path).output();
        fs::remove_file(path).unwrap();
        result.unwrap()
    };
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    String::from_utf8(output.stderr).unwrap()
}

fn parallel() -> Value {
    json!({"schema_version":1,"graph":{"nodes":[
        {"id":"zero","op":{"constant":0}},
        {"id":"z","op":"divide","inputs":["zero","zero"]},
        {"id":"a\n@daq \"測定\"","op":"divide","inputs":["zero","zero"]},
        {"id":"hidden","op":{"constant":"private sample"}}
    ]}})
}

#[test]
fn bilingual_errors_are_one_line_each_and_single_errors_keep_legacy_format() {
    let project = parallel();
    let mut single = project.clone();
    single["graph"]["nodes"].as_array_mut().unwrap().remove(2);
    for (lang, primary, related, message) in [
        ("ja", "主原因", "関連原因", "ゼロで除算できません。"),
        ("en", "Primary", "Related", "Division by zero."),
    ] {
        for browser in [false, true] {
            assert_eq!(
                failure(&project, lang, browser),
                format!(
                    "{primary} [DIV_ZERO] {message} {:?}\n{related} [DIV_ZERO] {message} \"z\"\n",
                    "a\n@daq \"測定\""
                )
            );
            assert_eq!(
                failure(&single, lang, browser),
                format!("[DIV_ZERO] {message} \"z\"\n")
            );
        }
    }
}

#[test]
fn failed_cleanup_is_visible_after_the_main_failure() {
    let mut project: Value =
        serde_json::from_str(include_str!("../../../examples/phase25/warmup.onm")).unwrap();
    for def in project["subgraphs"].as_array_mut().unwrap() {
        if def["id"] == "heat" {
            def["graph"]["nodes"][3]["op"]["while_loop"]["max_iterations"] = json!(1);
        }
        if def["id"] == "reset" {
            def["graph"]["nodes"][2]["op"] = json!("divide");
        }
    }
    for browser in [false, true] {
        let error = failure(&project, "en", browser);
        let lines = error.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 2, "{error}");
        assert!(lines[0].starts_with("Primary [ITERATION_LIMIT]"), "{error}");
        assert!(lines[1].starts_with("Related [DIV_ZERO]"), "{error}");
        assert!(lines[1].contains("run[cleanup]/reset@1/standby"), "{error}");
    }
}
