//! The review settings in `sj next` (specjutsu/changes/stage-models).

use std::path::Path;

use assert_cmd::Command;

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("HOME", root.join("home"))
        .args(args);
    c
}

/// A project with one change, `demo`, and one open task.
fn project(extra: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("specjutsu.toml"),
        format!("schema = 1\nmode = \"guided\"\n{extra}"),
    )
    .unwrap();
    sj(root, &["spec", "new", "demo"]).assert().success();
    std::fs::write(
        root.join("specjutsu/changes/demo/tasks.md"),
        "# Tasks\n\n## 1. Docs\n- [ ] 1.1 Write the readme (no-scenario: docs)\n",
    )
    .unwrap();
    dir
}

fn stdout(root: &Path, args: &[&str]) -> String {
    let out = sj(root, args)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

// spec: LOOP-106
#[test]
fn loop_106_default_review_settings() {
    let dir = project("");
    let out = stdout(dir.path(), &["next", "demo"]);
    assert!(
        out.lines()
            .any(|l| l == "review: plan, per-task, final, 3 rounds"),
        "{out}"
    );

    let dir = project("\n[review]\nplan = false\n");
    let out = stdout(dir.path(), &["next", "demo"]);
    assert!(
        out.lines()
            .any(|l| l == "review: per-task, final, 3 rounds"),
        "{out}"
    );
}

// spec: LOOP-107
#[test]
fn loop_107_configured_review_settings() {
    let dir = project("\n[review]\nplan = true\nper_task = false\nmax_rounds = 2\n");
    let out = stdout(dir.path(), &["next", "demo"]);
    assert!(
        out.lines().any(|l| l == "review: plan, final, 2 rounds"),
        "{out}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&stdout(dir.path(), &["next", "demo", "--json"])).unwrap();
    assert_eq!(
        json["review"],
        serde_json::json!({"plan": true, "per_task": false, "final": true, "max_rounds": 2})
    );
}

// spec: LOOP-144
#[test]
fn loop_144_a_one_task_change_needs_no_final_review() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let config = root.join("specjutsu.toml");
    std::fs::write(&config, "schema = 1\nmode = \"guided\"\n").unwrap();
    sj(root, &["spec", "new", "fix-typo"]).assert().success();
    let tasks = root.join("specjutsu/changes/fix-typo/tasks.md");
    let one = "# Tasks\n\n## 1. Fix\n- [ ] 1.1 Fix the message (AUTH-005)\n";

    std::fs::write(&tasks, one).unwrap();
    let out = stdout(root, &["next", "fix-typo"]);
    assert!(
        out.lines().any(|l| l == "review: plan, per-task, 3 rounds"),
        "{out}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&stdout(root, &["next", "fix-typo", "--json"])).unwrap();
    assert_eq!(json["review"]["final"], serde_json::json!(false), "{json}");

    std::fs::write(
        &tasks,
        format!("{one}- [ ] 1.2 Document the message (AUTH-005)\n"),
    )
    .unwrap();
    let out = stdout(root, &["next", "fix-typo"]);
    assert!(
        out.lines()
            .any(|l| l == "review: plan, per-task, final, 3 rounds"),
        "{out}"
    );

    std::fs::write(&tasks, one).unwrap();
    std::fs::write(
        &config,
        "schema = 1\nmode = \"guided\"\n\n[review]\nper_task = false\n",
    )
    .unwrap();
    let out = stdout(root, &["next", "fix-typo"]);
    assert!(
        out.lines().any(|l| l == "review: plan, final, 3 rounds"),
        "{out}"
    );

    std::fs::write(&config, "schema = 1\nmode = \"guided\"\n").unwrap();
    std::fs::write(
        &tasks,
        "# Tasks\n\n## 1. Docs\n- [ ] 1.1 Document UTF-8 output (no-scenario: docs)\n",
    )
    .unwrap();
    let out = stdout(root, &["next", "fix-typo"]);
    assert!(
        out.lines()
            .any(|l| l == "review: plan, per-task, final, 3 rounds"),
        "{out}"
    );
}
