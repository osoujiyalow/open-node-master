//! CTL-013. Run a pinned subgraph, publish timing rows only after success.
#![forbid(unsafe_code)]
#![cfg(not(target_family = "wasm"))]

use serde_json::{Value, json};
use std::{
    fs,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

fn project() -> Value {
    let body = |version, operation| {
        json!({
            "id":"計測","version":version,"output":"y","exports":["stored"],
            "graph":{"nodes":[
                {"id":"x","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"zero","op":{"constant":0}},
                {"id":"stored","op":"add","inputs":["x","zero"]},
                {"id":"y","op":operation,"inputs":["stored","x"]}
            ]}
        })
    };
    // Both the main graph and the other version fail if evaluated with zero.
    json!({
        "schema_version":2,"layout":{},
        "graph":{"nodes":[
            {"id":"zero","op":{"constant":0}},
            {"id":"fail","op":"divide","inputs":["zero","zero"]},
            {"id":"out","op":"display","inputs":["fail"]}
        ]},
        "subgraphs":[body(1,"divide"),body(2,"add")]
    })
}

fn plan() -> Value {
    json!({"target":{"id":"計測","version":2},"args":[3],"period_us":2000,
           "phase_us":375,"iterations":3,"strict":false})
}

fn invoke(
    lang: &str,
    request: Value,
    existing: bool,
    expected_error: Option<&str>,
) -> Option<(Value, String)> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "onm-region-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("計測 定義.onm");
    let plan_file = dir.join("周期 条件.json");
    let csv = dir.join("実測 結果.csv");
    let document = project().to_string();
    let config = request.to_string();
    fs::write(&source, &document).unwrap();
    fs::write(&plan_file, &config).unwrap();
    if existing {
        fs::write(&csv, b"original").unwrap();
    }
    let result = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .current_dir(&dir)
        .args(["--lang", lang, "timing", "region"])
        .arg(&source)
        .arg(&plan_file)
        .arg(&csv)
        .output()
        .unwrap();
    let answer = if let Some(code) = expected_error {
        assert!(!result.status.success(), "{result:?}");
        assert!(result.stdout.is_empty(), "{result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(code),
            "{result:?}"
        );
        if existing {
            assert_eq!(fs::read(&csv).unwrap(), b"original");
        } else {
            assert!(!csv.exists());
        }
        None
    } else {
        assert!(result.status.success(), "{result:?}");
        Some((
            serde_json::from_slice(&result.stdout).unwrap(),
            fs::read_to_string(&csv).unwrap(),
        ))
    };
    assert_eq!(fs::read_to_string(&source).unwrap(), document);
    assert_eq!(fs::read_to_string(&plan_file).unwrap(), config);
    assert_eq!(
        fs::read_dir(&dir).unwrap().count(),
        if csv.exists() { 3 } else { 2 }
    );
    fs::remove_dir_all(dir).unwrap();
    answer
}

#[test]
fn pinned_version_skips_main_and_records_phase_locked_rows() {
    for lang in ["ja", "en"] {
        let (summary, csv) = invoke(lang, plan(), false, None).unwrap();
        assert_eq!(summary["iterations"], 3);
        assert_eq!(summary["output"].as_f64(), Some(6.));
        assert_eq!(summary["exports"]["stored"].as_f64(), Some(3.));
        let mut lines = csv.lines();
        assert_eq!(
            lines.next(),
            Some("index,target_ns,start_ns,finish_ns,deadline_ns,overrun_ns,skipped")
        );
        let period = 2_000_000;
        let mut next = 375_000;
        for i in 0..3 {
            let [index, target, start, finish, deadline, overrun, skipped]: [u64; 7] = lines
                .next()
                .unwrap()
                .split(',')
                .map(|n| n.parse::<u64>().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert_eq!(index, i);
            assert_eq!(target, next);
            assert!(target <= start && start <= finish);
            assert_eq!(deadline, target + period);
            assert_eq!(overrun, finish.saturating_sub(deadline));
            assert_eq!(
                skipped,
                if overrun == 0 {
                    0
                } else {
                    overrun / period + 1
                }
            );
            next = deadline + skipped * period;
        }
        assert_eq!(lines.next(), None);
    }
}

#[test]
fn rejected_and_failed_calls_do_not_publish_partial_results() {
    for (pointer, value, code) in [
        ("/strict", json!(true), "UNSUPPORTED"),
        ("/period_us", json!(0), "ARGUMENT"),
        ("/phase_us", json!(2000), "ARGUMENT"),
        ("/iterations", json!(10001), "ARGUMENT"),
        ("/period_us", json!(20000000), "LIMIT"),
        ("/args", json!(["3"]), "TYPE"),
        ("/target/version", json!(99), "UNKNOWN_GRAPH"),
    ] {
        let mut config = plan();
        *config.pointer_mut(pointer).unwrap() = value;
        invoke("ja", config, false, Some(code));
    }
    let mut config = plan();
    config["target"]["version"] = json!(1);
    config["args"] = json!([0]);
    invoke("en", config, false, Some("DIV_ZERO"));
}

#[test]
fn an_existing_csv_is_preserved() {
    invoke("en", plan(), true, Some("EXISTS"));
}
