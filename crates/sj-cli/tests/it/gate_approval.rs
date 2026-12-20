//! GATE-190..GATE-193, SPEC-117 (specjutsu/changes/spec-approval): `sj gate --base` checks the
//! approval of every open change at head the way `sj verify` does.

use crate::support;

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use support::Repo;

const CONFIG: &str = "[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                      [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const CHANGE: &str = "openspec/changes/add-oauth-login";

const AUTH_005: &str = "#### Scenario: AUTH-005 Redirect to the provider\n\
                        - **WHEN** the user picks OAuth\n- **THEN** they are redirected\n\n";
const AUTH_006: &str = "#### Scenario: AUTH-006 Callback returns a session\n\
                        - **WHEN** the provider calls back\n- **THEN** the status is 200\n\n";

const FIX: &str =
    "        fix: ask the user to approve the new text, then run sj spec approve add-oauth-login";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-19");
    c
}

struct Out {
    code: Option<i32>,
    stdout: String,
    /// stdout then stderr.
    all: String,
}

fn gate(root: &Path) -> Out {
    let out = sj(root, &["gate", "--base", "main"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

/// The delta spec of `add-oauth-login` with the given scenario blocks.
fn delta(scenarios: &[&str]) -> String {
    format!(
        "## ADDED Requirements\n\n### Requirement: OAuth login\n\
         The system SHALL sign users in with OAuth.\n\n{}",
        scenarios.concat()
    )
}

/// `main` in `mode` with an `oauth` that returns 0, then a `feature` branch that adds the
/// change `add-oauth-login` (AUTH-005, AUTH-006), approved when `approved` is set, and
/// commits tests for both that fail on `main` and the code that makes them pass.
fn feature(mode: &str, approved: bool) -> Repo {
    let repo = Repo::with_lib("pub fn oauth() -> u16 {\n    0\n}\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"{mode}\"\n\n{CONFIG}"),
    );
    repo.commit("config");
    repo.branch("feature");
    repo.write(
        &format!("{CHANGE}/proposal.md"),
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n",
    );
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &delta(&[AUTH_005, AUTH_006]),
    );
    repo.write(
        &format!("{CHANGE}/tasks.md"),
        "# Tasks\n\n- [ ] 1.1 OAuth login (AUTH-005, AUTH-006)\n",
    );
    sj(repo.path(), &["spec", "validate", "add-oauth-login"])
        .assert()
        .success();
    if approved {
        sj(repo.path(), &["spec", "approve", "add-oauth-login"])
            .assert()
            .success();
        assert!(repo.path().join(CHANGE).join("approval").is_file());
    }
    repo.commit("spec: add-oauth-login");
    repo.write(
        "tests/oauth.rs",
        "#[test]\nfn auth_005_redirects_to_the_provider() {\n    assert_eq!(demo::oauth(), 200);\n}\n\n\
         #[test]\nfn auth_006_callback_returns_a_session() {\n    assert_eq!(demo::oauth(), 200);\n}\n",
    );
    repo.write("src/lib.rs", "pub fn oauth() -> u16 {\n    200\n}\n");
    repo.commit("feat: oauth login");
    repo
}

#[test]
fn gate_190_a_scenario_edited_after_approval_fails_the_gate() {
    const LINE: &str = "fail    spec-changed add-oauth-login: modified AUTH-006";
    let repo = feature("guided", true);
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &delta(&[AUTH_005, &AUTH_006.replace("is 200", "is 2xx")]),
    );
    repo.commit("spec: edit AUTH-006");

    let out = gate(repo.path());
    let lines: Vec<&str> = out.stdout.lines().collect();
    let i = lines
        .iter()
        .position(|l| *l == LINE)
        .unwrap_or_else(|| panic!("no `{LINE}` line in:\n{}", out.all));
    assert_eq!(lines.get(i + 1).copied(), Some(FIX), "{}", out.all);
    assert_eq!(out.code, Some(1), "{}", out.all);
}

#[test]
fn gate_192_an_unapproved_change_fails_the_gate_only_in_strict_mode() {
    const LINE: &str =
        "unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)";

    let repo = feature("guided", false);
    assert!(!repo.path().join(CHANGE).join("approval").exists());
    let out = gate(repo.path());
    assert!(
        !out.all.lines().any(|l| l.contains("unapproved")),
        "guided: mentions `unapproved`:\n{}",
        out.all
    );
    assert!(
        out.stdout.starts_with("gate: pass"),
        "guided: gate did not pass:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(0), "{}", out.all);

    let repo = feature("strict", false);
    let out = gate(repo.path());
    assert!(
        out.stdout.lines().any(|l| l == format!("fail    {LINE}")),
        "strict: no `{LINE}` failure in:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}

/// Where `sj spec archive` put `add-oauth-login`: it names the folder after the real date, so the
/// date is not assumed.
fn archived(root: &Path) -> PathBuf {
    let found: Vec<PathBuf> = std::fs::read_dir(root.join("openspec/changes/archive"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with("-add-oauth-login"))
        .collect();
    assert_eq!(found.len(), 1, "archived copies: {found:?}");
    found[0].clone()
}

#[test]
fn gate_191_a_change_archived_on_the_branch_is_still_checked() {
    const LINE: &str = "fail    spec-changed add-oauth-login: modified AUTH-006";
    let repo = feature("guided", true);
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &delta(&[AUTH_005, &AUTH_006.replace("is 200", "is 2xx")]),
    );
    repo.write(
        &format!("{CHANGE}/tasks.md"),
        "# Tasks\n\n- [x] 1.1 OAuth login (AUTH-005, AUTH-006)\n",
    );
    repo.commit("spec: edit AUTH-006");

    sj(repo.path(), &["spec", "archive", "add-oauth-login"])
        .assert()
        .success();
    assert!(!repo.path().join(CHANGE).exists());
    assert!(archived(repo.path()).join("approval").is_file());
    repo.commit("spec: archive add-oauth-login");

    let out = gate(repo.path());
    assert!(
        out.stdout.lines().any(|l| l == LINE),
        "no `{LINE}` line in:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}

/// The hash recorded for `id` in an approval file's `<ID> <hash>` lines.
fn approval_hash(text: &str, id: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let mut parts = l.split(' ');
        (parts.next() == Some(id))
            .then(|| parts.next().map(str::to_string))
            .flatten()
    })
}

#[test]
fn spec_117_an_archived_change_can_be_approved_again() {
    let repo = feature("guided", true);
    let edited = delta(&[AUTH_005, &AUTH_006.replace("is 200", "is 2xx")]);
    repo.write(&format!("{CHANGE}/specs/auth/spec.md"), &edited);
    repo.write(
        &format!("{CHANGE}/tasks.md"),
        "# Tasks\n\n- [x] 1.1 OAuth login (AUTH-005, AUTH-006)\n",
    );
    repo.commit("spec: edit AUTH-006");
    sj(repo.path(), &["spec", "archive", "add-oauth-login"])
        .assert()
        .success();
    let archived = archived(repo.path());
    let approval = archived.join("approval");
    assert!(approval.is_file());
    repo.commit("spec: archive add-oauth-login");

    let archived_spec = std::fs::read_to_string(archived.join("specs/auth/spec.md")).unwrap();
    let new_006 = sj_core::authoring::approval::scenario_hashes(&archived_spec)
        .into_iter()
        .find(|(id, _)| id == "AUTH-006")
        .map(|(_, h)| h)
        .unwrap();
    let before = std::fs::read_to_string(&approval).unwrap();
    assert_ne!(
        approval_hash(&before, "AUTH-006").as_deref(),
        Some(new_006.as_str()),
        "the archived approval already matches AUTH-006:\n{before}"
    );

    let out = sj(repo.path(), &["spec", "approve", "add-oauth-login"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(
        stdout, "modified AUTH-006\napproved add-oauth-login: 2 scenarios\n",
        "{all}"
    );
    assert_eq!(out.status.code(), Some(0), "{all}");

    let after = std::fs::read_to_string(&approval).unwrap();
    assert_eq!(
        approval_hash(&after, "AUTH-006").as_deref(),
        Some(new_006.as_str()),
        "{after}"
    );
}

#[test]
fn gate_193_a_re_approval_on_the_branch_is_shown_to_reviewers() {
    const LINE: &str = "info    re-approved add-oauth-login: modified AUTH-006";
    let repo = Repo::with_lib("pub fn oauth() -> u16 {\n    0\n}\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"guided\"\n\n{CONFIG}"),
    );
    repo.write(
        &format!("{CHANGE}/proposal.md"),
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n",
    );
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &delta(&[AUTH_005, AUTH_006]),
    );
    repo.write(
        &format!("{CHANGE}/tasks.md"),
        "# Tasks\n\n- [ ] 1.1 OAuth login (AUTH-005, AUTH-006)\n",
    );
    sj(repo.path(), &["spec", "approve", "add-oauth-login"])
        .assert()
        .success();
    assert!(repo.path().join(CHANGE).join("approval").is_file());
    repo.commit("spec: add-oauth-login, approved");

    repo.branch("feature");
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &delta(&[AUTH_005, &AUTH_006.replace("is 200", "is 2xx")]),
    );
    sj(repo.path(), &["spec", "approve", "add-oauth-login"])
        .assert()
        .success();
    repo.commit("spec: edit AUTH-006, re-approved");
    repo.write(
        "tests/oauth.rs",
        "#[test]\nfn auth_005_redirects_to_the_provider() {\n    assert_eq!(demo::oauth(), 200);\n}\n\n\
         #[test]\nfn auth_006_callback_returns_a_session() {\n    assert_eq!(demo::oauth(), 200);\n}\n",
    );
    repo.write("src/lib.rs", "pub fn oauth() -> u16 {\n    200\n}\n");
    repo.commit("feat: oauth login");

    let out = gate(repo.path());
    assert!(
        out.stdout.starts_with("gate: pass"),
        "gate did not pass:\n{}",
        out.all
    );
    assert!(
        out.stdout.lines().any(|l| l == LINE),
        "no `{LINE}` line in:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(0), "{}", out.all);
}
