//! Runs the validator as a user would and checks its output and exit code.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const BINARY: &str = env!("CARGO_BIN_EXE_validate_checklist");

fn row(id: usize) -> Value {
    json!({"id": format!("{id:02}"), "status": "Pass", "evidence": "Observed one action label"})
}

fn passing_rows() -> Vec<Value> {
    (1..=32).map(row).collect()
}

fn run(command: &mut Command, input: &str) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("command starts");
    let mut stdin = child.stdin.take().expect("stdin is piped");
    stdin.write_all(input.as_bytes()).expect("input is read");
    drop(stdin);
    child.wait_with_output().expect("command finishes")
}

fn validate(document: &Value) -> Output {
    run(Command::new(BINARY).arg("-"), &document.to_string())
}

#[track_caller]
fn assert_summary(output: &Output, code: i32, expected: Value) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(code), "stderr: {stderr}");
    assert_eq!(stderr, "");
    let summary: Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(summary, expected);
}

#[track_caller]
fn assert_rejected(output: &Output, message: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "stderr: {stderr}");
    assert!(output.stdout.is_empty());
    assert!(stderr.contains(message), "stderr: {stderr}");
}

fn all_pass() -> Value {
    json!({
        "overall": "Pass",
        "counts": {"Pass": 32, "Fail": 0, "Not applicable": 0},
        "defects": [],
        "unverified": [],
    })
}

#[test]
fn all_32_checks_pass() {
    assert_summary(&validate(&json!(passing_rows())), 0, all_pass());
}

#[test]
fn every_check_is_required() {
    for absent in 1..=32 {
        let mut rows = passing_rows();
        rows.remove(absent - 1);
        let message = format!("missing IDs: {absent:02}\n");
        assert_rejected(&validate(&json!(rows)), &message);
    }
}

#[test]
fn a_33rd_check_is_rejected() {
    let mut rows = passing_rows();
    rows.push(row(33));
    assert_rejected(&validate(&json!(rows)), "unknown id \"33\"");
}

#[test]
fn duplicate_ids_are_rejected() {
    let mut rows = passing_rows();
    rows.push(row(7));
    assert_rejected(&validate(&json!(rows)), "duplicate IDs: 07\n");
}

#[test]
fn duplicate_compact_keys_are_rejected() {
    let input = r#"{"01":{"pass":"One label"},"01":{"defect":"Two labels"}}"#;
    let output = run(&mut Command::new(BINARY), input);
    assert_rejected(&output, "duplicate JSON key \"01\"");
}

#[test]
fn mixed_failures_are_totalled() {
    let mut rows = passing_rows();
    rows[31] = json!({"id": "32", "status": "Fail", "evidence": "Checkbox opens the invoice"});
    rows[7] = json!({"id": "08", "status": "Fail", "evidence": "Label is cut off"});
    rows[24] = json!({"id": "25", "status": "Fail", "missing": "Need a live view for hover"});
    rows[20] = json!({"id": "21", "status": "Not applicable", "reason": "Invoices need no photos"});
    let expected = json!({
        "overall": "Fail",
        "counts": {"Pass": 28, "Fail": 3, "Not applicable": 1},
        "defects": ["08", "32"],
        "unverified": ["25"],
    });
    assert_summary(&validate(&json!(rows)), 1, expected);
}

#[test]
fn all_not_applicable_does_not_pass() {
    let ids: Vec<String> = (1..=32).map(|id| format!("{id:02}")).collect();
    let mut document = json!({});
    document[ids.join(" ")] = json!({"na": "The change has no interface"});
    let expected = json!({
        "overall": "Not applicable",
        "counts": {"Pass": 0, "Fail": 0, "Not applicable": 32},
        "defects": [],
        "unverified": [],
    });
    assert_summary(&validate(&document), 1, expected);
}

/// The launcher must build outside the skill and pass everything through.
#[cfg(unix)]
#[test]
fn launcher_preserves_the_command_line_interface() {
    use std::fs;
    use std::path::Path;

    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join("launcher files");
    fs::create_dir_all(&work).expect("work directory is created");
    fs::write(
        work.join("my results.json"),
        json!(passing_rows()).to_string(),
    )
    .expect("results are written");
    let launcher = || {
        let mut command = Command::new(concat!(env!("CARGO_MANIFEST_DIR"), "/validate_checklist"));
        command
            .current_dir(&work)
            .env("XDG_CACHE_HOME", work.join("cache"));
        command
    };

    // The first run also builds, so it proves that the build leaves stdin alone.
    let input = json!(passing_rows()).to_string();
    assert_summary(&run(launcher().arg("-"), &input), 0, all_pass());
    assert_summary(&run(launcher().arg("my results.json"), ""), 0, all_pass());
    assert_rejected(&run(launcher().args(["a", "b c"]), ""), "argument \"b c\"");
    assert!(work.join("cache/web-design-craft").is_dir());
}
