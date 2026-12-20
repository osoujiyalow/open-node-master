#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = env::temp_dir().join(format!(
            "onm4-{}-{} 移行試験",
            process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn input(&self, bytes: &[u8]) -> PathBuf {
        let path = self.0.join("原本.onm");
        fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn migrate(input: &Path, output: &Path) -> Output {
    let original = fs::read(input).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("migrate")
        .arg(input)
        .arg(output)
        .output()
        .unwrap();
    assert_eq!(
        fs::read(input).unwrap(),
        original,
        "source changed: {input:?}"
    );
    result
}

fn run(path: &Path) -> Value {
    let result = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("run")
        .arg(path)
        .output()
        .unwrap();
    assert!(result.status.success(), "{path:?}: {result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn upgrade(dir: &Sandbox, source: &Path) -> PathBuf {
    let dest = dir.0.join("変換後 v2.onm");
    let result = migrate(source, &dest);
    assert!(result.status.success(), "{source:?}: {result:?}");
    let bytes = fs::read(&dest).unwrap();
    let project: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(project["schema_version"], 2);
    assert!(project["subgraphs"].is_array());
    assert!(project["layout"].is_object());

    let again = dir.0.join("再変換.onm");
    let result = migrate(&dest, &again);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        fs::read(again).unwrap(),
        bytes,
        "v2 migration is not stable"
    );
    dest
}

#[test]
fn all_seven_examples_keep_outputs_and_layout_after_migration() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for name in [
        "bilingual.onm",
        "temperature.onm",
        "phase25/calibration.onm",
        "phase25/energy.onm",
        "phase25/inspection.onm",
        "phase25/warmup.onm",
        "phase35/waveform.onm",
    ] {
        // Exercise the CLI on a disposable copy even if source preservation regresses.
        let dir = Sandbox::new();
        let bytes = fs::read(examples.join(name)).unwrap();
        let before: Value = serde_json::from_slice(&bytes).unwrap();
        let source = dir.input(&bytes);
        let expected = run(&source);
        assert!(!expected.as_object().unwrap().is_empty(), "{name}");
        let dest = upgrade(&dir, &source);
        let after: Value = serde_json::from_slice(&fs::read(&dest).unwrap()).unwrap();
        assert_eq!(after["layout"], before["layout"], "{name}");
        assert_eq!(run(&dest), expected, "{name}");
    }
}

#[test]
fn v1_defaults_are_materialized_without_normalizing_unicode() {
    let dir = Sandbox::new();
    let source = dir.input(
        &serde_json::to_vec(&json!({
            "schema_version":1,
            "graph":{"nodes":[
                {"id":"文字","op":{"constant":"が / か\u{3099} 😀"}},
                {"id":"表示","label":"測定結果 / Result","op":"display","inputs":["文字"]}
            ]}
        }))
        .unwrap(),
    );
    let dest = upgrade(&dir, &source);
    let project: Value = serde_json::from_slice(&fs::read(&dest).unwrap()).unwrap();
    assert_eq!(project["subgraphs"], json!([]));
    assert_eq!(project["layout"], json!({}));
    assert_eq!(run(&dest), json!({"表示":"が / か\u{3099} 😀"}));
}

#[test]
fn refuses_existing_destination_and_in_place_migration() {
    let dir = Sandbox::new();
    let source = dir.input(include_bytes!("../../../examples/bilingual.onm"));
    let dest = dir.0.join("既存.onm");
    let sentinel = b"already exists";
    fs::write(&dest, sentinel).unwrap();
    assert!(!migrate(&source, &dest).status.success());
    assert_eq!(fs::read(&dest).unwrap(), sentinel);
    assert!(!migrate(&source, &source).status.success());
}

#[test]
fn malformed_or_unsupported_input_never_creates_output() {
    let cases: &[&[u8]] = &[
        b"\xff",
        b"{",
        br#"{"schema_version":99,"graph":{"nodes":[]},"layout":{},"subgraphs":[]}"#,
        br#"{"schema_version":2,"graph":{"nodes":[]},"layout":{}}"#,
        br#"{"schema_version":2,"graph":{"nodes":[]},"subgraphs":[]}"#,
    ];
    for bytes in cases {
        let dir = Sandbox::new();
        let source = dir.input(bytes);
        let dest = dir.0.join("未作成.onm");
        let result = migrate(&source, &dest);
        assert!(!result.status.success(), "unexpected success for {bytes:?}");
        assert!(!result.stderr.is_empty(), "missing diagnostic");
        assert!(!dest.exists(), "partial migration for {bytes:?}");
    }
}
