//! The `[apply] pairing` setting (specjutsu/changes/pairing).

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

/// Run `sj next` with `[apply]` holding `line`; it must exit 2. Returns stderr.
fn refused(root: &Path, line: &str) -> String {
    std::fs::write(
        root.join("specjutsu.toml"),
        format!("schema = 1\nmode = \"guided\"\n\n[apply]\n{line}\n"),
    )
    .unwrap();
    let out = sj(root, &["next", "demo"])
        .assert()
        .code(2)
        .get_output()
        .stderr
        .clone();
    String::from_utf8(out).unwrap()
}

// spec: CONF-074
#[test]
fn conf_074_a_bad_pairing_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("specjutsu.toml"),
        "schema = 1\nmode = \"guided\"\n",
    )
    .unwrap();
    sj(root, &["spec", "new", "demo"]).assert().success();
    std::fs::write(
        root.join("specjutsu/changes/demo/tasks.md"),
        "# Tasks\n\n## 1. Docs\n- [ ] 1.1 Write the readme (no-scenario: docs)\n",
    )
    .unwrap();

    let err = refused(root, "pairing = \"both\"");
    for value in ["both", "split", "single", "auto"] {
        assert!(err.contains(value), "no `{value}` in:\n{err}");
    }

    let err = refused(root, "pairng = \"single\"");
    assert!(err.contains("unknown key `pairng`"), "{err}");
}

const REFRESH: &str = "- [ ] 1.1 Refresh tokens (AUTH-005)";

/// Set the lines after the header of `specjutsu.toml` and the only task of the change `demo`.
fn set(root: &Path, extra: &str, task: &str) {
    std::fs::write(
        root.join("specjutsu.toml"),
        format!("schema = 1\nmode = \"guided\"\n{extra}"),
    )
    .unwrap();
    std::fs::write(
        root.join("specjutsu/changes/demo/tasks.md"),
        format!("# Tasks\n\n## 1. Work\n{task}\n"),
    )
    .unwrap();
}

/// A project with one change, `demo`, whose config ends in `extra` and whose task is `task`.
fn project(extra: &str, task: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("specjutsu.toml"),
        "schema = 1\nmode = \"guided\"\n",
    )
    .unwrap();
    sj(dir.path(), &["spec", "new", "demo"]).assert().success();
    set(dir.path(), extra, task);
    dir
}

fn next(root: &Path) -> String {
    let out = sj(root, &["next", "demo"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    String::from_utf8(out).unwrap()
}

fn next_json(root: &Path) -> serde_json::Value {
    let out = sj(root, &["next", "demo", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    serde_json::from_slice(&out).unwrap()
}

fn pairing_lines(out: &str) -> Vec<&str> {
    out.lines().filter(|l| l.starts_with("pairing:")).collect()
}

// spec: LOOP-149
#[test]
fn loop_149_pairing_is_split_unless_configured() {
    let dir = project("", REFRESH);
    let out = next(dir.path());
    assert_eq!(pairing_lines(&out), ["pairing: split"], "{out}");
    let json = next_json(dir.path());
    assert_eq!(
        json.get("pairing"),
        Some(&serde_json::json!("split")),
        "{json}"
    );
}

// spec: LOOP-150
#[test]
fn loop_150_a_task_with_no_scenario_has_no_pairing() {
    let single = "\n[apply]\npairing = \"single\"\n";
    let dir = project(single, REFRESH);
    let out = next(dir.path());
    assert_eq!(pairing_lines(&out), ["pairing: single"], "{out}");

    // The marker decides, also when the task line mentions a scenario ID.
    for task in [
        "- [ ] 1.1 Update the README (no-scenario: docs)",
        "- [ ] 1.1 Update the README for AUTH-005 (no-scenario: docs)",
    ] {
        set(dir.path(), single, task);
        let out = next(dir.path());
        assert!(pairing_lines(&out).is_empty(), "{task}\n{out}");
        let json = next_json(dir.path());
        assert_eq!(
            json.get("pairing"),
            Some(&serde_json::Value::Null),
            "{task}\n{json}"
        );
    }
}

const AUTO: &str = "\n[apply]\npairing = \"auto\"\n";

fn spec(root: &Path, capability: &str, scenarios: &str) {
    let dir = root.join("specjutsu/changes/demo/specs").join(capability);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("spec.md"),
        format!(
            "## ADDED Requirements\n\n### Requirement: Behaviour\nThe system SHALL behave.\n\n{scenarios}"
        ),
    )
    .unwrap();
}

// spec: LOOP-151
#[test]
fn loop_151_auto_picks_single_only_for_one_plain_scenario() {
    let dir = project(AUTO, REFRESH);
    let root = dir.path();
    spec(
        root,
        "auth",
        "#### Scenario: AUTH-005 Refresh a token\n\
         - **WHEN** a token is about to expire\n\
         - **THEN** it is refreshed\n\n\
         #### Scenario: AUTH-006 Revoke a token\n\
         - **WHEN** a token is revoked\n\
         - **THEN** it is refused\n\n\
         #### Scenario: AUTH-007 Name the property step\n\
         - **WHEN** a scenario is described\n\
         - **THEN** the text **FOR ALL** is printed\n",
    );
    spec(
        root,
        "pay",
        "#### Scenario: PAY-020 A refund never exceeds the payment\n\
         - **FOR ALL** payments and refund requests\n\
         - **WHEN** a refund is made\n\
         - **THEN** it never exceeds the payment\n\n\
         #### Scenario: PAY-021 A charge is never negative\n\
         - **for all** payments\n\
         - **WHEN** a charge is made\n\
         - **THEN** it is not negative\n",
    );
    for (ids, expected) in [
        ("AUTH-005", "pairing: single"),
        ("AUTH-005, AUTH-006", "pairing: split"),
        ("PAY-020", "pairing: split"),
        ("PAY-021", "pairing: split"),
        ("AUTH-007", "pairing: single"),
    ] {
        set(root, AUTO, &format!("- [ ] 1.1 Refresh tokens ({ids})"));
        let out = next(root);
        assert_eq!(pairing_lines(&out), [expected], "({ids}):\n{out}");
    }
}

// spec: LOOP-152
#[test]
fn loop_152_auto_picks_split_when_it_cannot_read_the_scenario() {
    let dir = project(AUTO, "- [ ] 1.1 Refresh tokens (AUTH-099)");
    let out = next(dir.path());
    assert_eq!(pairing_lines(&out), ["pairing: split"], "{out}");
}
