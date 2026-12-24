#![forbid(unsafe_code)]
use std::{fs, process::Command};

#[test]
fn describe_ports_without_terminal_escape_sequences_or_duplicate_keys() {
    let path = std::env::temp_dir().join(format!("onm-help-{}.json", std::process::id()));
    let run = |lang: &str, request: &str| {
        fs::write(&path, request).unwrap();
        Command::new(env!("CARGO_BIN_EXE_onm-cli"))
            .args([
                "--lang",
                lang,
                "subgraph-help",
                "../../examples/typed_call.onm",
            ])
            .arg(&path)
            .output()
            .unwrap()
    };
    let query =
        r#"{"target":{"id":"計測","version":2},"descriptions":{"arg":"<b>試験</b>\u001b[2J"}}"#;
    for (lang, word) in [("ja", "必須"), ("en", "Required")] {
        let output = run(lang, query);
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains(word) && text.contains("<b>試験</b>") && text.contains("i32"));
        assert!(!text.contains('\x1b') && !text.ends_with("\n\n"));
    }
    let invalid = run("ja", r#"{"target":{"id":"計測","version":2,"version":1}}"#);
    assert!(!invalid.status.success() && invalid.stdout.is_empty());
    fs::remove_file(path).unwrap();
}
