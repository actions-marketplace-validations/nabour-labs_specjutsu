//! ADAPT-122 (specjutsu/changes/spec-approval): the pre-edit hook warns when the agent edits
//! a delta spec of an approved change.

use crate::approved;

use std::path::Path;

use assert_cmd::Command;

const CHANGE: &str = "specjutsu/changes/add-oauth-login";

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn hook(root: &Path) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(["hook", "claude", "pre-edit", "--root"])
        .arg(root)
        .env_remove("CLAUDE_PROJECT_DIR");
    c
}

fn edit(root: &Path, rel: &str) -> String {
    let path = root.join(rel).to_string_lossy().replace('\\', "/");
    format!(
        r#"{{"session_id":"s","hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{{"file_path":"{path}","old_string":"a","new_string":"b"}}}}"#
    )
}

/// A project in `mode` with one open change, `add-oauth-login`, whose next task names
/// AUTH-005.
fn project(mode: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(
        root,
        "specjutsu.toml",
        &format!(
            "schema = 1\nmode = \"{mode}\"\n\n[[package]]\npath = \"apps/api\"\n\n\
             [[package.suite]]\nrunner = \"vitest\"\ntests = [\"**/*.test.ts\"]\n"
        ),
    );
    put(root, "apps/api/src/auth.ts", "export const auth = 1\n");
    put(root, "specjutsu/specs/.gitkeep", "");
    put(
        root,
        &format!("{CHANGE}/proposal.md"),
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n",
    );
    put(
        root,
        &format!("{CHANGE}/specs/auth/spec.md"),
        "## ADDED Requirements\n\n### Requirement: OAuth login\n\
         The system SHALL sign users in with OAuth.\n\n\
         #### Scenario: AUTH-005 Redirect to the provider\n\
         - **WHEN** the user picks OAuth\n- **THEN** they are redirected\n\n",
    );
    put(
        root,
        &format!("{CHANGE}/tasks.md"),
        "- [ ] 1.1 OAuth login (AUTH-005)\n",
    );
    dir
}

#[test]
fn adapt_122_editing_an_approved_delta_spec_warns() {
    let dir = project("guided");
    approved::approve(dir.path(), "add-oauth-login");
    assert!(
        dir.path().join(CHANGE).join("approval").is_file(),
        "fixture: sj spec approve writes the approval file"
    );
    let out = hook(dir.path())
        .write_stdin(edit(
            dir.path(),
            "specjutsu/changes/add-oauth-login/specs/auth/spec.md",
        ))
        .assert()
        .code(0)
        .get_output()
        .clone();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout is one JSON object ({e}): {stdout:?}"));
    let ctx = v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap_or_else(|| panic!("no additionalContext: {v}"));
    assert!(
        ctx.lines().any(|l| l
            == "specjutsu: add-oauth-login is approved; changing its scenarios needs the user's approval again (sj spec approve add-oauth-login)"),
        "{ctx}"
    );
}

const AUTH_005: &str = "#### Scenario: AUTH-005 Redirect to the provider\n\
                        - **WHEN** the user picks OAuth\n- **THEN** they are redirected\n\n";
const AUTH_006: &str = "#### Scenario: AUTH-006 Callback returns a session\n\
                        - **WHEN** the provider calls back\n- **THEN** the status is 200\n\n";

fn auth_delta(scenarios: &[&str]) -> String {
    format!(
        "## ADDED Requirements\n\n### Requirement: OAuth login\n\
         The system SHALL sign users in with OAuth.\n\n{}",
        scenarios.concat()
    )
}

/// A cargo project in `mode` whose active task of `add-oauth-login` names AUTH-005 and
/// AUTH-006, both with a red run, approved, then AUTH-006 edited after approval.
fn edited_after_approval(mode: &str) -> tempfile::TempDir {
    let dir = approved_with_red_runs(mode);
    put(
        dir.path(),
        &format!("{CHANGE}/specs/auth/spec.md"),
        &auth_delta(&[AUTH_005, &AUTH_006.replace("is 200", "is 2xx")]),
    );
    dir
}

/// A cargo project in `mode` whose active task of `add-oauth-login` names AUTH-005 and
/// AUTH-006, both with a red run, then approved.
fn approved_with_red_runs(mode: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(
        root,
        "specjutsu.toml",
        &format!(
            "schema = 1\nmode = \"{mode}\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
             [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n"
        ),
    );
    put(root, "src/auth.rs", "pub fn auth() {}\n");
    put(root, "specjutsu/specs/.gitkeep", "");
    put(
        root,
        &format!("{CHANGE}/proposal.md"),
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n",
    );
    put(
        root,
        &format!("{CHANGE}/specs/auth/spec.md"),
        &auth_delta(&[AUTH_005, AUTH_006]),
    );
    put(
        root,
        &format!("{CHANGE}/tasks.md"),
        "- [ ] 1.1 OAuth login (AUTH-005, AUTH-006)\n",
    );
    let mut runs = String::new();
    for (id, test) in [
        ("AUTH-005", "auth_005_redirects_to_the_provider"),
        ("AUTH-006", "auth_006_callback_returns_a_session"),
    ] {
        runs.push_str(&format!(
            "{{\"v\":1,\"run\":\"r\",\"ts\":1,\"tree\":\"t\",\"test\":\"tests/auth.rs::{test}\",\"ids\":[\"{id}\"],\"result\":\"failed\"}}\n"
        ));
    }
    put(root, ".specjutsu/ledger/runs.jsonl", &runs);
    approved::approve(root, "add-oauth-login");
    dir
}

const HELD: &str = "specs changed since approval: modified AUTH-006; \
                    ask the user, then sj spec approve add-oauth-login";

#[test]
fn adapt_123_source_edits_are_held_while_the_specs_differ_from_the_approval() {
    // Guided: blocked, the reason on stderr, unprefixed like every block reason.
    let dir = edited_after_approval("guided");
    let out = hook(dir.path())
        .write_stdin(edit(dir.path(), "src/auth.rs"))
        .assert()
        .code(2)
        .get_output()
        .clone();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.lines().any(|l| l == HELD),
        "no `{HELD}` line in stderr:\n{stderr}"
    );

    // Advisory: allowed, with the same line as a warning.
    let dir = edited_after_approval("advisory");
    let out = hook(dir.path())
        .write_stdin(edit(dir.path(), "src/auth.rs"))
        .assert()
        .code(0)
        .get_output()
        .clone();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout is one JSON object ({e}): {stdout:?}"));
    let ctx = v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap_or_else(|| panic!("no additionalContext: {v}"));
    assert!(
        ctx.lines().any(|l| l == format!("specjutsu: {HELD}")),
        "{ctx}"
    );
}

#[test]
fn adapt_124_an_unreadable_approval_holds_source_edits_too() {
    let dir = approved_with_red_runs("guided");
    let approval = dir.path().join(CHANGE).join("approval");
    let text = std::fs::read_to_string(&approval).unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    assert!(lines.len() >= 3, "fixture: approval has a line 3:\n{text}");
    lines[2] = "not a valid line";
    std::fs::write(&approval, format!("{}\n", lines.join("\n"))).unwrap();

    let out = hook(dir.path())
        .write_stdin(edit(dir.path(), "src/auth.rs"))
        .assert()
        .code(2)
        .get_output()
        .clone();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let held = "specs changed since approval: approval line 3 unreadable; \
                ask the user, then sj spec approve add-oauth-login";
    assert!(
        stderr.lines().any(|l| l == held),
        "no `{held}` line in stderr:\n{stderr}"
    );
}
