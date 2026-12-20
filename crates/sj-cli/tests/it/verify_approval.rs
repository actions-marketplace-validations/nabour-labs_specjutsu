//! LOOP-205..LOOP-212 (specjutsu/changes/spec-approval): `sj verify` reports a change whose
//! scenarios differ from its approval, or that has no approval, by the project's mode, and
//! `sj status` shows the approval state.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const CONFIG: &str = "[[package]]\npath = \".\"\nsources = [\"**/*.rs\"]\n\n\
                      [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const CHANGE: &str = "openspec/changes/add-oauth-login";

const AUTH_005: &str = "#### Scenario: AUTH-005 Redirect to the provider\n\
                        - **WHEN** the user picks OAuth\n- **THEN** they are redirected\n\n";
const AUTH_006: &str = "#### Scenario: AUTH-006 Callback returns a session\n\
                        - **WHEN** the provider calls back\n- **THEN** the status is 200\n\n";
const AUTH_007: &str = "#### Scenario: AUTH-007 Logout ends the session\n\
                        - **WHEN** the user logs out\n- **THEN** the session ends\n\n";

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

fn run(root: &Path, args: &[&str]) -> Out {
    let out = sj(root, args).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

fn set_mode(repo: &Repo, mode: &str) {
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"{mode}\"\n\n{CONFIG}"),
    );
}

/// The delta spec of `add-oauth-login` with the given scenario blocks.
fn delta(scenarios: &[&str]) -> String {
    format!(
        "## ADDED Requirements\n\n### Requirement: OAuth login\n\
         The system SHALL sign users in with OAuth.\n\n{}",
        scenarios.concat()
    )
}

/// A repo on `main` in `mode`, then a `feature` branch with the change `add-oauth-login`
/// holding `scenarios`, named by task 1.1 as `ids`.
fn repo(mode: &str, scenarios: &[&str], ids: &str) -> Repo {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    set_mode(&repo, mode);
    repo.commit("config");
    repo.branch("feature");
    repo.write(
        &format!("{CHANGE}/proposal.md"),
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n",
    );
    repo.write(&format!("{CHANGE}/specs/auth/spec.md"), &delta(scenarios));
    repo.write(
        &format!("{CHANGE}/tasks.md"),
        &format!("# Tasks\n\n- [ ] 1.1 OAuth login ({ids})\n"),
    );
    sj(repo.path(), &["spec", "validate", "add-oauth-login"])
        .assert()
        .success();
    repo
}

fn approve(repo: &Repo) {
    sj(repo.path(), &["spec", "approve", "add-oauth-login"])
        .assert()
        .success();
    assert!(repo.path().join(CHANGE).join("approval").is_file());
}

/// Write `tests` failing, record red, then make them pass with a source change and record
/// green, so every scenario of the change is proven.
fn prove(repo: &Repo, tests: &[&str]) {
    let write = |body: &str| {
        let src: Vec<String> = tests
            .iter()
            .map(|t| format!("#[test]\nfn {t}() {{ {body} }}\n"))
            .collect();
        repo.write("tests/oauth.rs", &src.join("\n"));
    };
    write("panic!(\"red\");");
    repo.commit("red");
    sj(repo.path(), &["test"]).assert().code(1);
    repo.write("src/lib.rs", "pub fn oauth() {}\n");
    write("demo::oauth(); assert_eq!(1 + 1, 2);");
    repo.commit("green");
    sj(repo.path(), &["test"]).assert().success();
}

/// LOOP-205's change: approved with AUTH-005 and AUTH-006, then AUTH-006's THEN edited from
/// `is 200` to `is 2xx`, with both scenarios proven.
fn edited_after_approval(mode: &str) -> Repo {
    let repo = repo(mode, &[AUTH_005, AUTH_006], "AUTH-005, AUTH-006");
    approve(&repo);
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &delta(&[AUTH_005, &AUTH_006.replace("is 200", "is 2xx")]),
    );
    prove(
        &repo,
        &[
            "auth_005_redirects_to_the_provider",
            "auth_006_callback_returns_a_session",
        ],
    );
    repo
}

const MODIFIED: &str = "spec-changed add-oauth-login: modified AUTH-006";

#[test]
fn loop_205_a_scenario_edited_after_approval_fails_verify() {
    let repo = edited_after_approval("guided");

    let out = run(repo.path(), &["verify", "--fresh"]);
    let lines: Vec<&str> = out.stdout.lines().collect();
    let i = lines
        .iter()
        .position(|l| *l == MODIFIED)
        .unwrap_or_else(|| panic!("no `{MODIFIED}` line in:\n{}", out.all));
    assert_eq!(
        lines.get(i + 1).copied(),
        Some("        fix: ask the user to approve the new text, then run sj spec approve add-oauth-login"),
        "{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);

    let out = run(repo.path(), &["verify", "--json"]);
    let json: serde_json::Value =
        serde_json::from_str(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", out.all));
    let found = json["problems"].as_array().into_iter().flatten().any(|p| {
        p["kind"] == "spec-changed"
            && p["change"] == "add-oauth-login"
            && p["ids"] == serde_json::json!(["AUTH-006"])
    });
    assert!(found, "{json}");
}

#[test]
fn loop_206_added_and_removed_scenarios_count_as_changes() {
    let repo = repo("strict", &[AUTH_005, AUTH_006], "AUTH-005, AUTH-006");
    approve(&repo);
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &delta(&[AUTH_006, AUTH_007]),
    );
    repo.write(
        &format!("{CHANGE}/tasks.md"),
        "# Tasks\n\n- [ ] 1.1 OAuth login (AUTH-006, AUTH-007)\n",
    );
    prove(
        &repo,
        &[
            "auth_006_callback_returns_a_session",
            "auth_007_logout_ends_the_session",
        ],
    );

    let out = run(repo.path(), &["verify", "--fresh"]);
    assert!(
        out.stdout
            .lines()
            .any(|l| l == "spec-changed add-oauth-login: added AUTH-007, removed AUTH-005"),
        "{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}

#[test]
fn loop_207_a_change_with_no_approval_follows_the_mode() {
    const LINE: &str =
        "unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)";
    let repo = repo("guided", &[AUTH_005, AUTH_006], "AUTH-005, AUTH-006");
    prove(
        &repo,
        &[
            "auth_005_redirects_to_the_provider",
            "auth_006_callback_returns_a_session",
        ],
    );
    assert!(!repo.path().join(CHANGE).join("approval").exists());

    let out = run(repo.path(), &["verify", "--fresh"]);
    assert!(
        !out.all.lines().any(|l| l.contains("unapproved")),
        "guided: mentions `unapproved`:\n{}",
        out.all
    );
    assert!(out.stdout.lines().any(|l| l == "verify: ok"), "{}", out.all);
    assert_eq!(out.code, Some(0), "{}", out.all);

    set_mode(&repo, "strict");
    repo.commit("strict");
    let out = run(repo.path(), &["verify", "--fresh"]);
    assert!(
        out.stdout.lines().any(|l| l == LINE),
        "strict: no `{LINE}` problem in:\n{}",
        out.all
    );
    assert!(!out.stdout.contains("verify: ok"), "{}", out.all);
    assert_eq!(out.code, Some(1), "{}", out.all);
}

#[test]
fn loop_208_advisory_mode_only_warns_about_a_changed_spec() {
    let repo = edited_after_approval("advisory");

    let out = run(repo.path(), &["verify", "--fresh"]);
    assert!(
        out.all
            .lines()
            .any(|l| l.starts_with("warn") && l.ends_with(MODIFIED)),
        "no `{MODIFIED}` warning in:\n{}",
        out.all
    );
    assert!(
        !out.stdout.lines().any(|l| l == MODIFIED),
        "printed as a problem:\n{}",
        out.all
    );
    assert!(out.stdout.lines().any(|l| l == "verify: ok"), "{}", out.all);
    assert_eq!(out.code, Some(0), "{}", out.all);
}

#[test]
fn loop_209_small_and_bug_changes_skip_the_approval_check() {
    const CONTROL: &str =
        "unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)";
    // `add-oauth-login`, the control: an ordinary change with neither marker nor approval.
    let repo = repo("strict", &[AUTH_005, AUTH_006], "AUTH-005, AUTH-006");
    assert!(!repo.path().join(CHANGE).join("approval").exists());

    // `fix-rounding`, as `sj spec new --bug` scaffolds it: a reproduction and a keep scenario.
    let bug = "openspec/changes/fix-rounding";
    repo.write(
        &format!("{bug}/proposal.md"),
        "## Why\n\nTotals round down.\n\nKind: bug\n\n## Current Behaviour\n\n\
         - 2.5 rounds to 2.\n\n## Expected Behaviour\n\n- 2.5 rounds to 3.\n\n\
         ## Unchanged Behaviour\n\n- 2.4 rounds to 2.\n",
    );
    repo.write(
        &format!("{bug}/specs/pay/spec.md"),
        "## ADDED Requirements\n\n### Requirement: Rounding\n\
         The system SHALL round totals half up.\n\n\
         #### Scenario: PAY-012 Halves round up\n\
         - **WHEN** a total is 2.5\n- **THEN** it rounds to 3\n\n\
         #### Scenario: PAY-013 [keep] Below a half rounds down\n\
         - **WHEN** a total is 2.4\n- **THEN** it rounds to 2\n",
    );
    repo.write(
        &format!("{bug}/tasks.md"),
        "# Tasks\n\n- [ ] 1.1 Round half up (PAY-012, PAY-013)\n",
    );

    // `tweak-help`, as `sj spec new --small` scaffolds it.
    let small = "openspec/changes/tweak-help";
    repo.write(
        &format!("{small}/proposal.md"),
        "## Why\n\nThe help text is vague.\n\nSize: small\n\n## What Changes\n\n\
         - Clearer help text.\n",
    );
    repo.write(
        &format!("{small}/specs/cli/spec.md"),
        "## ADDED Requirements\n\n### Requirement: Help\n\
         The system SHALL print clear help.\n\n\
         #### Scenario: CLI-001 Help names every command\n\
         - **WHEN** the user runs help\n- **THEN** every command is listed\n",
    );
    repo.write(
        &format!("{small}/tasks.md"),
        "# Tasks\n\n- [ ] 1.1 Help text (CLI-001)\n",
    );

    for change in ["fix-rounding", "tweak-help"] {
        sj(repo.path(), &["spec", "validate", change])
            .assert()
            .success();
    }
    assert!(!repo.path().join(bug).join("approval").exists());
    assert!(!repo.path().join(small).join("approval").exists());
    repo.commit("changes");

    let out = run(repo.path(), &["verify", "--fresh"]);
    for change in ["fix-rounding", "tweak-help"] {
        let flagged: Vec<&str> = out
            .all
            .lines()
            .filter(|l| {
                (l.contains("unapproved") || l.contains("spec-changed")) && l.contains(change)
            })
            .collect();
        assert!(
            flagged.is_empty(),
            "{change} flagged by the approval check: {flagged:?}\n{}",
            out.all
        );
    }
    assert!(
        out.all.lines().any(|l| l.trim() == CONTROL),
        "no `{CONTROL}` line for the control change:\n{}",
        out.all
    );
}

#[test]
fn loop_210_a_hand_edited_approval_file_is_reported() {
    const LINE: &str = "spec-changed add-oauth-login: approval line 4 unreadable";
    let repo = repo("guided", &[AUTH_005, AUTH_006], "AUTH-005, AUTH-006");
    approve(&repo);
    let file = repo.path().join(CHANGE).join("approval");
    let text = std::fs::read_to_string(&file).unwrap();
    let mut lines: Vec<&str> = text.lines().collect();
    assert!(lines.len() >= 4, "approval has under 4 lines:\n{text}");
    lines[3] = "AUTH-005 looks fine";
    std::fs::write(&file, format!("{}\n", lines.join("\n"))).unwrap();
    prove(
        &repo,
        &[
            "auth_005_redirects_to_the_provider",
            "auth_006_callback_returns_a_session",
        ],
    );

    let out = run(repo.path(), &["verify", "--fresh"]);
    let lines: Vec<&str> = out.stdout.lines().collect();
    let i = lines
        .iter()
        .position(|l| *l == LINE)
        .unwrap_or_else(|| panic!("no `{LINE}` line in:\n{}", out.all));
    assert_eq!(
        lines.get(i + 1).copied(),
        Some("        fix: ask the user to approve the new text, then run sj spec approve add-oauth-login"),
        "{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}

#[test]
fn loop_211_status_shows_a_changed_approval() {
    const LINE: &str = "  approval: changed (modified AUTH-006)";
    let repo = edited_after_approval("guided");

    let out = run(repo.path(), &["status", "add-oauth-login"]);
    assert_eq!(out.code, Some(0), "{}", out.all);
    assert!(
        out.stdout.lines().any(|l| l == LINE),
        "no `{LINE}` line in:\n{}",
        out.all
    );
    let n = out.stdout.lines().count();
    assert!(n <= 10, "{n} lines, over 10:\n{}", out.stdout);

    let out = run(repo.path(), &["status", "--json"]);
    assert_eq!(out.code, Some(0), "{}", out.all);
    let json: serde_json::Value =
        serde_json::from_str(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", out.all));
    let change = json
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c["name"] == "add-oauth-login")
        .unwrap_or_else(|| panic!("no add-oauth-login in {json}"));
    assert_eq!(change["approval"], "changed", "{json}");
}

#[test]
fn loop_212_next_warns_before_the_task_when_the_specs_changed() {
    const LINE: &str = "⚠ specs changed since approval: modified AUTH-006 \
                        (ask the user, then sj spec approve add-oauth-login)";
    let repo = edited_after_approval("guided");

    let out = run(repo.path(), &["next"]);
    assert_eq!(out.code, Some(0), "{}", out.all);
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines.first().copied(), Some(LINE), "{}", out.all);
    assert_eq!(
        lines.get(1).copied(),
        Some("change add-oauth-login"),
        "{}",
        out.all
    );
    assert!(
        lines
            .get(2)
            .is_some_and(|l| l.starts_with("task 1.1 OAuth login")),
        "no task line after the warning:\n{}",
        out.all
    );
}

#[test]
fn loop_213_withdrawing_an_approved_removal_counts_as_a_change() {
    const LINE: &str = "spec-changed add-oauth-login: restored auth: SMS login";
    const REMOVED: &str = "## REMOVED Requirements\n\n### Requirement: SMS login\n\
                           **Reason**: SMS is costly.\n**Migration**: sign in with OAuth.\n";
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    set_mode(&repo, "guided");
    repo.write(
        "openspec/specs/auth/spec.md",
        "# auth Specification\n\n## Purpose\nSign users in.\n\n## Requirements\n\n\
         ### Requirement: SMS login\nThe system SHALL send a code by SMS.\n",
    );
    repo.commit("config");
    repo.branch("feature");
    repo.write(
        &format!("{CHANGE}/proposal.md"),
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n- Drop SMS login.\n",
    );
    repo.write(
        &format!("{CHANGE}/specs/auth/spec.md"),
        &format!("{}\n{REMOVED}", delta(&[AUTH_005])),
    );
    repo.write(
        &format!("{CHANGE}/tasks.md"),
        "# Tasks\n\n- [ ] 1.1 OAuth login (AUTH-005)\n",
    );
    sj(repo.path(), &["spec", "validate", "add-oauth-login"])
        .assert()
        .success();
    approve(&repo);
    let approval = std::fs::read_to_string(repo.path().join(CHANGE).join("approval")).unwrap();
    assert!(
        approval.lines().any(|l| l == "removed auth: SMS login"),
        "{approval}"
    );

    // The removal is withdrawn: the delta spec keeps only the ADDED requirement.
    repo.write(&format!("{CHANGE}/specs/auth/spec.md"), &delta(&[AUTH_005]));
    prove(&repo, &["auth_005_redirects_to_the_provider"]);

    let out = run(repo.path(), &["verify", "--fresh"]);
    assert!(
        out.stdout.lines().any(|l| l == LINE),
        "no `{LINE}` line in:\n{}",
        out.all
    );
    assert_eq!(out.code, Some(1), "{}", out.all);
}
