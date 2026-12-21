#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    process::{self, Command, Stdio},
};

#[test]
fn native_and_worker_preserve_values_and_report_bad_records_without_partial_results() {
    let dir = env::temp_dir().join(format!("onm-measure-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let a = dir.join("測定表.csv");
    let b = dir.join("second.csv");
    fs::write(&a, "0,1.25\r\n1,2.50\r\n").unwrap();
    fs::write(&b, "0,2.75\n1,3.50").unwrap();
    let cli = || Command::new(env!("CARGO_BIN_EXE_onm-cli"));
    for (paths, expected) in [
        (vec![&a], json!({"values":[1.875],"display":["1.88"]})),
        (
            vec![&a, &b],
            json!({"values":[2.,3.],"display":["2.00","3.00"]}),
        ),
    ] {
        let native = cli()
            .args(["mean", "1", "2"])
            .args(&paths)
            .output()
            .unwrap();
        assert!(native.status.success(), "{:?}", native.stderr);
        assert_eq!(
            serde_json::from_slice::<Value>(&native.stdout).unwrap(),
            expected
        );
        let mut worker = cli()
            .arg("editor-measurement")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let tables: Vec<_> = paths
            .iter()
            .map(|p| fs::read_to_string(p).unwrap())
            .collect();
        let input = json!({"tables":tables, "column":1, "digits":2});
        worker
            .stdin
            .take()
            .unwrap()
            .write_all(input.to_string().as_bytes())
            .unwrap();
        let out = worker.wait_with_output().unwrap();
        assert!(out.status.success());
        assert_eq!(native.stdout, out.stdout);
    }
    for (data, code, ja, en) in [
        ("0,1\n1", "TABLE_COLUMNS", "列数", "Column counts"),
        ("", "NO_SAMPLES", "標本", "No samples"),
        ("0,3V", "NUM_RANGE", "数値", "numeric"),
    ] {
        fs::write(&b, data).unwrap();
        for (lang, message) in [("ja", ja), ("en", en)] {
            let out = cli()
                .args(["--lang", lang, "mean", "1", "2"])
                .arg(&b)
                .output()
                .unwrap();
            assert!(!out.status.success());
            assert!(out.stdout.is_empty());
            let error = String::from_utf8(out.stderr).unwrap();
            assert!(error.contains(code) && error.contains(message), "{error}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
