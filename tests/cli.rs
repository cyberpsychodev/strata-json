use std::{
    io::Write,
    process::{Command, Stdio},
};
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_strata-json"))
}
#[test]
fn help_does_not_open_a_file() {
    let out = cli().arg("--help").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("stdin"));
}
#[test]
fn stdin_and_file_agree() {
    let example = include_bytes!("../examples/events.ndjson");
    let mut child = cli()
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(example).unwrap();
    let pipe = child.wait_with_output().unwrap();
    let file = cli().arg("examples/events.ndjson").output().unwrap();
    assert!(pipe.status.success() && file.status.success());
    assert_eq!(pipe.stdout, file.stdout);
    let data: serde_json::Value = serde_json::from_slice(&file.stdout).unwrap();
    assert_eq!(data["records"], 3);
    assert_eq!(data["fields"][3]["missing"], 1);
}
#[test]
fn missing_file_fails() {
    assert!(!cli()
        .arg("missing.ndjson")
        .output()
        .unwrap()
        .status
        .success());
}
