use serde_json::{Value, json};
use std::process::Command;

#[test]
fn prepare_partial_schedule_without_a_project() {
    let sample =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/transfers.json");
    for speed in ["2", "0", "-1", "NaN", "inf"] {
        let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
            .arg("replay-transfers")
            .arg(&sample)
            .arg(speed)
            .output()
            .unwrap();
        if speed != "2" {
            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
            continue;
        }
        assert!(output.status.success());
        let replay: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(replay["incomplete"], true);
        assert_eq!(replay["run_id"], "測定 01");
        assert_eq!(replay["at_ns"], json!([0, 0, 500, 1000]));
        assert_eq!(replay["counts"][2]["count"], 2);
    }
}
