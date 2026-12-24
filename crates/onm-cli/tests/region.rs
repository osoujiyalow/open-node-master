//! CTL-012: selection precedes project I/O and preserves the native run/check contract.
#![forbid(unsafe_code)]

use std::process::{Command, Output};

const EXAMPLE: &str = "../../examples/bilingual.onm";
const MISSING: &str = "missing project 未使用.onm";

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("invoke onm-cli")
}

fn failure(args: &[&str], code: &str) -> String {
    let output = invoke(args);
    assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
    assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
    let message = String::from_utf8(output.stderr).expect("UTF-8 diagnostic");
    assert!(
        message.contains(&format!("[{code}]")),
        "{args:?}: {message}"
    );
    message
}

#[test]
fn only_selected_file_is_checked_or_run_in_both_languages() {
    // The first file does not exist, the last one is not a project. Both
    // must stay inactive. The selector uses exact UTF-8 condition names.
    let decomposed = "か\u{3099}";
    for lang in ["ja", "en"] {
        for (plain, conditional) in [("run", "run-region"), ("check", "check-region")] {
            let expected = invoke(&["--lang", lang, plain, EXAMPLE]);
            assert!(expected.status.success(), "{expected:?}");
            let mut args = vec!["--lang", lang, "--trace", conditional];
            args.extend(["--region", "未使用", decomposed, MISSING]);
            args.extend([
                "--define", "が", "true", "--region", "計測 A", "が", EXAMPLE,
            ]);
            args.extend(["--region", "別候補", decomposed, "Cargo.toml"]);
            args.extend(["--define", decomposed, "false"]);
            let selected = invoke(&args);
            assert!(selected.status.success(), "{selected:?}");
            assert_eq!(selected.stdout, expected.stdout);
            let log = String::from_utf8(selected.stderr).unwrap();
            if plain == "run" {
                let elapsed = if lang == "ja" {
                    "経過時間"
                } else {
                    "Elapsed time"
                };
                assert!(log.contains(elapsed) && log.contains("show_value"), "{log}");
            } else {
                assert!(log.is_empty(), "{log}");
            }
        }
    }
}

#[test]
fn conflicting_regions_are_reported_independently_of_argument_order() {
    for command in ["check-region", "run-region"] {
        for lang in ["ja", "en"] {
            let mut regions = [
                ["--region", "加熱", "heat", MISSING],
                ["--region", "冷却", "cool", MISSING],
            ];
            let mut reports = Vec::new();
            for _ in 0..2 {
                let mut args = vec!["--lang", lang, command, "--define", "heat", "true"];
                args.extend(regions[0]);
                args.extend(["--define", "cool", "true"]);
                args.extend(regions[1]);
                let message = failure(&args, "REGION");
                assert!(
                    message.contains("加熱") && message.contains("冷却"),
                    "{message}"
                );
                assert!(!message.contains("[IO]"), "{message}");
                reports.push(message);
                regions.reverse();
            }
            assert_eq!(reports[0], reports[1]);
        }
    }
}

#[test]
fn report_includes_every_match_unknown_condition_and_duplicate_id() {
    let mut args = vec!["--lang", "en", "run-region", "--define", "enabled", "true"];
    args.extend(["--region", "selected-id", "enabled", MISSING]);
    args.extend(["--region", "duplicate-id", "unknown-z", MISSING]);
    args.extend(["--region", "duplicate-id", "unknown-a", MISSING]);
    args.extend(["--region", "other-id", "unknown-z", MISSING]);
    let message = failure(&args, "REGION");
    for field in ["matched", "unknown", "invalid"] {
        assert!(message.contains(field), "{message}");
    }
    for value in ["selected-id", "unknown-a", "unknown-z", "duplicate-id"] {
        assert_eq!(message.matches(value).count(), 1, "{message}");
    }
    assert!(
        message.find("unknown-a") < message.find("unknown-z"),
        "{message}"
    );
}

#[test]
fn unresolved_or_inactive_selection_precedes_io_but_selected_path_is_checked() {
    for command in ["run-region", "check-region"] {
        let mut args = vec![command, "--region", "A", "use", MISSING];
        let unknown = failure(&args, "REGION");
        assert!(unknown.contains("use"), "{unknown}");
        args.extend(["--define", "use", "false"]);
        failure(&args, "REGION");
        *args.last_mut().unwrap() = "true";
        let io = failure(&args, "IO");
        assert!(io.contains("未使用"), "{io}");
    }
}

#[test]
fn argument_errors_are_not_selection_or_file_errors() {
    // Append malformed options to a valid selection to detect partial parsing.
    for invalid in [
        &["--define"][..],
        &["--define", "option"],
        &["--define", "option", "TRUE"],
        &["--define", "option", "1"],
        &["--define", " ", "false"],
        &["--define", "enabled", "true"],
        &["--define", "enabled", "false"],
        &["--region"],
        &["--region", "B"],
        &["--region", "B", "other"],
        &["--region", "B", "　", MISSING],
        &["--region", "B", "other", "  "],
        &["--other"],
        &[EXAMPLE],
    ] {
        let mut args = vec![
            "run-region",
            "--define",
            "enabled",
            "true",
            "--region",
            "A",
            "enabled",
            EXAMPLE,
        ];
        args.extend_from_slice(invalid);
        failure(&args, "ARGUMENT");
    }
    failure(
        &["--lang", "en", "check-region", "--define", "", "true"],
        "ARGUMENT",
    );
}

#[test]
fn diagnostics_preserve_unicode_in_a_single_json_record() {
    let id = "か\u{3099}\nnext";
    let message = failure(
        &[
            "run-region",
            "--define",
            "test",
            "true",
            "--region",
            id,
            "test",
            "a",
            "--region",
            "が",
            "test",
            "b",
        ],
        "REGION",
    );
    assert_eq!(message.lines().count(), 1);
    let report: serde_json::Value =
        serde_json::from_str(&message[message.find('{').unwrap()..]).unwrap();
    assert_eq!(report["matched"], serde_json::json!([id, "が"]));
}
