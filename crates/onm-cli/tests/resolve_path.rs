//! IDE-005. Resolve a project-relative path lexically, independent of process CWD.
#![forbid(unsafe_code)]

use std::{
    path::Path,
    process::{Command, Output},
};

const CLI: &str = env!("CARGO_BIN_EXE_onm-cli");

#[cfg(windows)]
const BASE: &str = r"C:\p\src";
#[cfg(not(windows))]
const BASE: &str = "/p/src";

fn invoke(lang: &str, cwd: &Path, base: &str, relative: &str) -> Output {
    Command::new(CLI)
        .current_dir(cwd)
        .args(["--lang", lang, "resolve-path", base, relative])
        .output()
        .unwrap()
}

fn resolved(lang: &str, cwd: &Path, base: &str, relative: &str) -> String {
    let output = invoke(lang, cwd, base, relative);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice::<String>(&output.stdout).unwrap()
}

fn reject(base: &str, relative: &str) {
    for lang in ["ja", "en"] {
        let output = invoke(lang, Path::new(env!("CARGO_MANIFEST_DIR")), base, relative);
        assert!(!output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(!output.stderr.is_empty(), "{output:?}");
    }
}

#[test]
fn same_answer_in_both_languages_from_different_working_directories() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let parent = crate_dir.parent().unwrap();
    let expected = Path::new(BASE).parent().unwrap().join("lib").join("a");
    for cwd in [crate_dir, parent] {
        for lang in ["ja", "en"] {
            assert_eq!(
                resolved(lang, cwd, BASE, "../lib/a"),
                expected.to_str().unwrap()
            );
        }
    }
}

#[test]
fn normalizes_both_inputs_and_clamps_at_the_root() {
    let cwd = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = Path::new(BASE).ancestors().last().unwrap();
    let base = format!("{BASE}/./folder//../temporary");
    let expected = Path::new(BASE).join("測定 😀").join("a.onm");
    assert_eq!(
        resolved("ja", cwd, &base, "../測定 😀/skip/..//./a.onm"),
        expected.to_str().unwrap()
    );
    assert_eq!(resolved("en", cwd, &base, ".."), BASE);
    assert_eq!(
        resolved("en", cwd, BASE, "../../../.."),
        root.to_str().unwrap()
    );
    assert_eq!(
        resolved("en", cwd, BASE, "../../../lib/a"),
        root.join("lib").join("a").to_str().unwrap()
    );
}

#[test]
fn nonexistent_directories_are_not_created() {
    let cwd = Path::new(env!("CARGO_MANIFEST_DIR"));
    let missing = std::env::temp_dir().join(format!("onm-resolve-{}", std::process::id()));
    assert!(!missing.exists());
    let expected = missing.join("未作成.onm");
    assert_eq!(
        resolved("ja", cwd, missing.to_str().unwrap(), "未作成.onm"),
        expected.to_str().unwrap()
    );
    assert!(!missing.exists());
}

#[test]
fn rejects_ambiguous_base_and_absolute_second_operand() {
    reject("p/src", "../lib/a");
    reject(".", "lib/a");
    reject(BASE, BASE);
}

#[cfg(windows)]
#[test]
fn rejects_drive_relative_and_rooted_windows_inputs() {
    reject(r"C:p\src", "lib");
    reject(r"\p\src", "lib");
    for input in [r"C:lib\a", r"\lib\a", "/lib/a", r"\\server\share\lib"] {
        reject(BASE, input);
    }
}

#[cfg(unix)]
#[test]
fn json_preserves_unix_file_names_with_quotes_and_newlines() {
    let cwd = Path::new(env!("CARGO_MANIFEST_DIR"));
    let name = "測定\n\"記録\".onm";
    assert_eq!(
        resolved("ja", cwd, BASE, name),
        Path::new(BASE).join(name).to_str().unwrap()
    );
}
