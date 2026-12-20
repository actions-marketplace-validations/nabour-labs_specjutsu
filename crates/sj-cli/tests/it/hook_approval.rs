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
