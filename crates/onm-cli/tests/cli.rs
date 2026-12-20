use std::process::Command;

#[test]
fn version_succeeds() {
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("--version")
        .output()
        .expect("CLI executable");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(stdout.contains("Open Node Master"));
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn rejects_unknown_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_onm-cli"))
        .arg("--not-implemented")
        .output()
        .expect("CLI executable");
    assert_eq!(output.status.code(), Some(2));
}
