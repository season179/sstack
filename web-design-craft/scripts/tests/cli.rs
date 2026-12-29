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

fn run(command: &mut Command, input: impl AsRef<[u8]>) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("command starts");
    let mut stdin = child.stdin.take().expect("stdin is piped");
    stdin.write_all(input.as_ref()).expect("input is read");
    drop(stdin);
    child.wait_with_output().expect("command finishes")
}

fn validate(document: &Value) -> Output {
    run(Command::new(BINARY).arg("-"), document.to_string())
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

#[test]
fn details_need_specific_visible_text() {
    let filler = [
        "",
        " -- !",
        "N/A",
        "TODO: tbd",
        "ＰＡＳＳ",                         // Fullwidth letters
        "ﬁne",                              // Ligature
        "ver\u{ad}ified",                   // Soft hyphen
        "p\u{200b}ass",                     // Zero-width space
        "\u{2060}\u{feff}",                 // Format controls only
        "\u{115f}\u{1160}\u{3164}\u{ffa0}", // Hangul fillers only
    ];
    for text in filler {
        let mut rows = passing_rows();
        rows[0]["evidence"] = json!(text);
        let message = "item 1 (id 01): \"evidence\" needs specific text";
        assert_rejected(&validate(&json!(rows)), message);
    }

    let specific = [
        "OK button closes the dialog",
        "16px",
        "Étiquette lisible",
        "间距一致",
        "\u{200b}Label fits",
    ];
    for text in specific {
        let mut rows = passing_rows();
        rows[0]["evidence"] = json!(text);
        assert_summary(&validate(&json!(rows)), 0, all_pass());
    }
}

#[test]
fn invalid_rows_are_rejected() {
    let cases = [
        (json!("01"), "item 1: must be an object"),
        (
            json!({"status": "Pass", "evidence": "One label"}),
            "\"id\" is required",
        ),
        (
            json!({"id": 1, "status": "Pass", "evidence": "One label"}),
            "unknown id 1.",
        ),
        (
            json!({"id": "1", "status": "Pass", "evidence": "One label"}),
            "unknown id \"1\"",
        ),
        (
            json!({"id": "01", "evidence": "One label"}),
            "\"status\" is required",
        ),
        (
            json!({"id": "01", "status": "pass", "evidence": "One label"}),
            "unknown status \"pass\"",
        ),
        (
            json!({"id": "01", "status": "Pass"}),
            "Pass needs exactly one detail field",
        ),
        (
            json!({"id": "01", "status": "Pass", "evidence": ["One label"]}),
            "\"evidence\" must be a string",
        ),
        (
            json!({"id": "01", "status": "Pass", "evidence": "One label", "note": "Extra"}),
            "unexpected key for Pass: \"note\"",
        ),
        (
            json!({"id": "01", "status": "Fail", "evidence": "Two labels", "missing": "No hover view"}),
            "Fail needs exactly one detail field",
        ),
        (
            json!({"id": "01", "status": "Fail", "missing": "TBD"}),
            "\"missing\" needs specific text",
        ),
        (
            json!({"id": "01", "status": "Not applicable", "reason": "Not applicable"}),
            "\"reason\" needs specific text",
        ),
    ];
    for (invalid, message) in cases {
        let mut rows = passing_rows();
        rows[0] = invalid;
        assert_rejected(&validate(&json!(rows)), message);
    }
}

#[test]
fn invalid_compact_entries_are_rejected() {
    let cases = [
        (json!({"01": "One label"}), "exactly one key"),
        (json!({"01": {}}), "exactly one key"),
        (json!({"01": {"Pass": "One label"}}), "exactly one key"),
        (
            json!({"01": {"pass": "One label", "defect": "Two labels"}}),
            "exactly one key",
        ),
        (
            json!({"01 02": {"pass": "One label"}}),
            "only \"na\" may group IDs",
        ),
        (json!({"01  02": {"na": "No photos"}}), "use single spaces"),
        (json!({" 01": {"na": "No photos"}}), "use single spaces"),
        (
            json!({"01 02": {"na": "No photos"}, "02": {"pass": "One label"}}),
            "duplicate IDs: 02\n",
        ),
        (json!({"01": {"na": 1}}), "\"reason\" must be a string"),
        (
            json!({"01": {"defect": "failed"}}),
            "\"evidence\" needs specific text",
        ),
    ];
    for (document, message) in cases {
        assert_rejected(&validate(&document), message);
    }
}

#[test]
fn invalid_documents_are_rejected() {
    let cases: [(&[u8], &str); 6] = [
        (b"", "invalid JSON"),
        (b"[", "invalid JSON"),
        (b"[NaN]", "invalid JSON"),
        (b"[] []", "invalid JSON"),
        (b"null", "top level must be"),
        (b"[\"\xff\"]", "not valid UTF-8 (byte 2)"),
    ];
    for (input, message) in cases {
        assert_rejected(&run(&mut Command::new(BINARY), input), message);
    }
}

#[test]
fn command_line_errors_are_reported() {
    let cases: [(&[&str], &str); 5] = [
        (&["--bad"], "unrecognized argument \"--bad\"\nusage:"),
        (
            &["one.json", "two.json"],
            "unrecognized argument \"two.json\"\nusage:",
        ),
        (&["no such file.json"], "cannot open \"no such file.json\""),
        (&["--", "--help"], "cannot open \"--help\""),
        (&[env!("CARGO_MANIFEST_DIR")], "error: cannot "),
    ];
    for (args, message) in cases {
        assert_rejected(&run(Command::new(BINARY).args(args), ""), message);
    }
}

/// Concurrent first runs must publish one usable binary and leave no build trees.
#[cfg(unix)]
#[test]
fn launcher_builds_in_a_cache_and_preserves_the_command_line_interface() {
    use std::path::{Path, PathBuf};
    use std::{env, fs};

    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join("launcher files");
    if work.exists() {
        fs::remove_dir_all(&work).expect("previous files are removed");
    }
    let temp = work.join("temp");
    let xdg = work.join("xdg");
    // Install the skill inside an unrelated Cargo workspace, as a user's project may be.
    let project = work.join("project");
    let scripts = project.join(".claude/skills/web-design-craft/scripts");
    for directory in [&temp, &xdg, &scripts] {
        fs::create_dir_all(directory).expect("fixture directory is created");
    }
    fs::write(project.join("Cargo.toml"), "[workspace]\nmembers = []\n")
        .expect("workspace manifest is written");
    fs::create_dir(project.join(".cargo")).unwrap();
    fs::write(
        project.join(".cargo/config.toml"),
        "[build]\nrustflags = ['--invalid-parent-flag']\n",
    )
    .expect("parent compiler settings are written");
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "validate_checklist.rs",
        "validate_checklist",
    ] {
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(file),
            scripts.join(file),
        )
        .expect("skill file is copied");
    }
    let input = json!(passing_rows()).to_string();
    fs::write(project.join("my results.json"), &input).expect("results are written");

    // Only the cache location should change when these cases replace HOME.
    let user_home = env::home_dir().expect("home directory is known");
    let cargo_home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| user_home.join(".cargo"));
    let rustup_home = env::var_os("RUSTUP_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| user_home.join(".rustup"));
    let launcher = |home: &str, temp: &Path| {
        let mut command = Command::new(scripts.join("validate_checklist"));
        command
            .current_dir(&project)
            .env_remove("XDG_CACHE_HOME")
            .env("CARGO_HOME", &cargo_home)
            .env("RUSTUP_HOME", &rustup_home)
            .env("HOME", home)
            .env("TMPDIR", temp);
        command
    };
    let entries = |directory: &Path| -> Vec<PathBuf> {
        fs::read_dir(directory)
            .expect("directory is readable")
            .map(|entry| entry.expect("entry is readable").path())
            .collect()
    };

    // Without a usable cache or temp directory, stop with one clear error.
    for home in ["", "relative home"] {
        let output = run(&mut launcher(home, &work.join("deleted temp")), "");
        assert_rejected(&output, "error: ");
        assert_eq!(String::from_utf8_lossy(&output.stderr).lines().count(), 1);
    }

    // Toolchains can keep their own files in TMPDIR, such as macOS's xcrun_db.
    fs::write(temp.join("toolchain-state"), "unrelated").unwrap();
    let fallback_caches = || {
        entries(&temp)
            .into_iter()
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("web-design-craft-")
            })
            .collect::<Vec<_>>()
    };
    std::thread::scope(|scope| {
        let first = scope.spawn(|| run(&mut launcher("", &temp), &input));
        let second = run(&mut launcher("relative home", &temp), &input);
        assert_summary(&first.join().unwrap(), 0, all_pass());
        assert_summary(&second, 0, all_pass());
    });
    assert!(!project.join("relative home").exists());

    // Move that build to XDG_CACHE_HOME and check that no fallback cache reappears.
    let caches = fallback_caches();
    assert_eq!(caches.len(), 1, "one private cache: {caches:?}");
    let versions = entries(&caches[0]);
    assert_eq!(versions.len(), 1);
    assert_eq!(
        entries(&versions[0]),
        [versions[0].join("validate_checklist")]
    );
    fs::rename(&caches[0], xdg.join("web-design-craft")).expect("cache is moved");
    let cached = || {
        let mut command = launcher("", &temp);
        command.env("XDG_CACHE_HOME", &xdg);
        command
    };
    assert_summary(&run(cached().arg("my results.json"), ""), 0, all_pass());
    assert_rejected(&run(cached().args(["a", "b c"]), ""), "argument \"b c\"");
    assert_eq!(run(cached().arg("-"), "{}").status.code(), Some(2));
    assert!(fallback_caches().is_empty());
    assert_eq!(
        fs::read(temp.join("toolchain-state")).unwrap(),
        b"unrelated"
    );
    assert!(!scripts.join("target").exists());
}
