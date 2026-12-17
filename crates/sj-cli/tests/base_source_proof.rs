//! LOOP-080, LOOP-082, LOOP-085, LOOP-086, LOOP-087, LOOP-088 (specjutsu/changes/prove-red-against-base-source): an `sj test`
//! red run counts only when the branch's changed source files still matched the merge-base.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

fn sj(repo: &Repo, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(repo.path());
    c
}

fn auth(body: &str) -> String {
    format!("pub fn refresh(ttl: i32) -> bool {{ {body} }}\n")
}

/// The branch of LOOP-080, committed green: AUTH-006 red only after `src/auth.rs` changed,
/// AUTH-007 red while it still matched `main`, no gate run. `tasks` is the change's tasks.md.
fn branch_with_auth_006_red_only_after_source_changed(tasks: &str) -> Repo {
    // `main`, strict, with `src/auth.rs` and `src/billing.rs`.
    let repo = Repo::with_lib("pub mod auth;\npub mod billing;\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write("src/auth.rs", &auth("let _ = ttl; true"));
    repo.write("src/billing.rs", "pub fn total() -> i32 { 1 }\n");
    repo.commit("chore: auth and billing");

    // The branch adds AUTH-006 and AUTH-007 with their tests.
    repo.branch("feature");
    repo.add_change(
        "auth",
        &[
            ("AUTH-006", "Rejects expired tokens"),
            ("AUTH-007", "Rejects negative lifetimes"),
        ],
    );
    repo.write("openspec/changes/auth/tasks.md", tasks);
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::auth::refresh(0));\n}\n\n\
         #[test]\nfn auth_007_rejects_negative() {\n    assert!(!demo::auth::refresh(-1));\n}\n",
    );
    repo.commit("test(AUTH-006, AUTH-007): red");
    // AUTH-007 red while `src/auth.rs` still matches `main`.
    sj(&repo, &["test", "AUTH-007"]).assert().code(1);

    // A later `main` changes `src/billing.rs`, merged into the branch.
    repo.git(&["checkout", "-q", "main"]);
    repo.write("src/billing.rs", "pub fn total() -> i32 { 2 }\n");
    repo.commit("feat: billing");
    repo.git(&["checkout", "-q", "feature"]);
    repo.git(&[
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.com",
        "merge",
        "-q",
        "--no-edit",
        "main",
    ]);

    // AUTH-006 red only after a first edit of `src/auth.rs`.
    repo.write("src/auth.rs", &auth("ttl >= 0"));
    sj(&repo, &["test", "AUTH-006"]).assert().code(1);

    repo.write("src/auth.rs", &auth("ttl > 0"));
    sj(&repo, &["test", "AUTH-006"]).assert().success();
    sj(&repo, &["test", "AUTH-007"]).assert().success();
    repo.commit("feat(AUTH-006, AUTH-007): green");
    repo
}

#[test]
fn loop_080_a_red_run_after_the_source_changed_does_not_prove_an_added_scenario() {
    let repo = branch_with_auth_006_red_only_after_source_changed(
        "- [ ] 1.1 Reject expired tokens (AUTH-006)\n- [ ] 1.2 Reject negative lifetimes (AUTH-007)\n",
    );

    let out = sj(&repo, &["verify"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven AUTH-006 (red only after source changed: src/auth.rs)")
        .unwrap_or_else(|| panic!("no unproven AUTH-006 line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
    assert!(
        !lines.iter().any(|l| l.starts_with("unproven AUTH-007")),
        "unproven AUTH-007 line in:\n{out}"
    );

    sj(&repo, &["gate", "--base", "main"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — 2 scenarios proven (2 red:assert)\n",
        ));
    sj(&repo, &["verify", "--fresh"])
        .assert()
        .success()
        .stdout("verify: ok\n");
}

#[test]
fn loop_086_strict_task_done_refuses_a_red_run_after_the_source_changed() {
    let repo = branch_with_auth_006_red_only_after_source_changed(
        "- [ ] 1.1 Reject negative lifetimes (AUTH-007)\n- [ ] 2.1 Reject expired tokens (AUTH-006)\n",
    );
    let tasks = repo.path().join("openspec/changes/auth/tasks.md");
    let before = std::fs::read(&tasks).unwrap();

    let out = sj(&repo, &["task", "done", "auth", "2.1"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unproven AUTH-006 (red only after source changed: src/auth.rs)")
        .unwrap_or_else(|| panic!("no unproven AUTH-006 line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
    assert_eq!(std::fs::read(&tasks).unwrap(), before, "tasks.md changed");
}

/// The branch of LOOP-085, committed green: AUTH-006's only red record, written while
/// `src/auth.rs` still matched `main`, with its tree rewritten to what `gone` returns. Returns
/// `sj verify`'s exit code and stdout.
fn verify_with_red_tree_rewritten(gone: impl Fn(&Repo) -> String) -> (Option<i32>, String) {
    let repo = Repo::with_lib("pub mod auth;\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write("src/auth.rs", &auth("let _ = ttl; true"));
    repo.commit("chore: auth");

    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-006", "Rejects expired tokens")]);
    repo.write(
        "openspec/changes/auth/tasks.md",
        "- [ ] 1.1 Reject expired tokens (AUTH-006)\n",
    );
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::auth::refresh(0));\n}\n",
    );
    repo.commit("test(AUTH-006): red");
    // The only red record for AUTH-006, while `src/auth.rs` still matches `main`.
    sj(&repo, &["test", "AUTH-006"]).assert().code(1);

    repo.write("src/auth.rs", &auth("ttl > 0"));
    sj(&repo, &["test", "AUTH-006"]).assert().success();
    repo.commit("feat(AUTH-006): green");

    let runs = repo.path().join(".specjutsu/ledger/runs.jsonl");
    let ledger = std::fs::read_to_string(&runs).unwrap();
    let red = ledger
        .lines()
        .find(|l| l.contains("\"result\":\"failed\""))
        .unwrap_or_else(|| panic!("no red record in:\n{ledger}"));
    let tree = red
        .split("\"tree\":\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    std::fs::write(&runs, ledger.replace(tree, &gone(&repo))).unwrap();

    let out = sj(&repo, &["verify"]).output().unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

/// The index of `unproven AUTH-006 (red run's tree is gone)` in `lines`, if any.
fn tree_gone_at(lines: &[&str]) -> Option<usize> {
    lines
        .iter()
        .position(|l| *l == "unproven AUTH-006 (red run's tree is gone)")
}

#[test]
fn loop_085_a_red_run_whose_tree_is_gone_does_not_count() {
    // A well-formed SHA-1 id no object has.
    let (code, out) =
        verify_with_red_tree_rewritten(|_| "0123456789abcdef0123456789abcdef01234567".into());
    assert_eq!(code, Some(1), "verify did not exit 1:\n{out}");
    let lines: Vec<&str> = out.lines().collect();
    let at = tree_gone_at(&lines).unwrap_or_else(|| panic!("no unproven AUTH-006 line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
}

#[test]
fn loop_085_a_red_run_whose_tree_is_a_sha256_id_in_a_sha1_repo_does_not_count() {
    let (code, out) = verify_with_red_tree_rewritten(|_| "0123456789abcdef".repeat(4));
    assert_eq!(code, Some(1), "verify did not exit 1:\n{out}");
    let lines: Vec<&str> = out.lines().collect();
    let at = tree_gone_at(&lines).unwrap_or_else(|| panic!("no unproven AUTH-006 line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
}

#[test]
fn loop_085_a_red_run_whose_tree_names_a_commit_does_not_count() {
    // `main`'s commit, whose `src/auth.rs` matches `main`: an object, but not a tree.
    let (code, out) =
        verify_with_red_tree_rewritten(|repo| repo.git(&["rev-parse", "main"]).trim().to_string());
    assert_eq!(code, Some(1), "verify did not exit 1:\n{out}");
    let lines: Vec<&str> = out.lines().collect();
    let at = tree_gone_at(&lines).unwrap_or_else(|| panic!("no unproven AUTH-006 line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
}

#[test]
fn loop_082_a_weak_test_for_an_existing_scenario_does_not_cover_a_source_change() {
    let hidden =
        |answer: &str| format!("pub fn hidden() -> (u16, Option<&'static str>) {{ {answer} }}\n");
    // `main`: WEB-001 with no test, and `hidden()` answering `(403, None)`.
    let repo = Repo::with_lib(&hidden("(403, None)"));
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write(
        "openspec/specs/web/spec.md",
        "# Web\n\n### Requirement: Hidden pages\nHidden pages SHALL answer 404.\n\n\
         #### Scenario: WEB-001 A forbidden page answers 404\n\
         - **WHEN** a user without access opens a hidden page\n\
         - **THEN** the answer is 404 with no redirect\n",
    );
    repo.commit("chore: web");

    // The branch: `(404, Some("/login"))`, a test asserting only the missing redirect, red.
    repo.branch("feature");
    repo.write("src/lib.rs", &hidden("(404, Some(\"/login\"))"));
    repo.write(
        "tests/web.rs",
        "#[test]\nfn web_001_forbidden_page_has_no_redirect() {\n    \
         assert_eq!(demo::hidden().1, None);\n}\n",
    );
    sj(&repo, &["test", "WEB-001"]).assert().code(1);

    // Then `(404, None)`, green.
    repo.write("src/lib.rs", &hidden("(404, None)"));
    sj(&repo, &["test", "WEB-001"]).assert().success();
    repo.commit("feat(WEB-001): green");

    let out = sj(&repo, &["verify"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == "unspecified change: src/lib.rs")
        .unwrap_or_else(|| panic!("no unspecified change line in:\n{out}"));
    let fix = lines.get(at + 1).copied().unwrap_or_default();
    assert!(
        fix.starts_with(
            "        fix: run sj gate --base main to check WEB-001 on the base code; if they pass there, "
        ),
        "no fix line after the unspecified change line in:\n{out}"
    );
}

#[test]
fn loop_087_an_implemented_keep_scenario_still_covers_a_source_change() {
    // `main`: WEB-002 marked `[keep]` with no test.
    let repo = Repo::with_lib("pub fn visible() -> u16 { 200 }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write(
        "openspec/specs/web/spec.md",
        "# Web\n\n### Requirement: Visible pages\nVisible pages SHALL answer 200.\n\n\
         #### Scenario: WEB-002 [keep] A visible page answers 200\n\
         - **WHEN** a user opens a visible page\n\
         - **THEN** the answer is 200\n",
    );
    repo.commit("chore: web");

    // The branch: a test for WEB-002 with only passed records, and an edit of `src/lib.rs`.
    repo.branch("feature");
    repo.write(
        "tests/web.rs",
        "#[test]\nfn web_002_visible_page_answers_200() {\n    \
         assert_eq!(demo::visible(), 200);\n}\n",
    );
    sj(&repo, &["test", "WEB-002"]).assert().success();
    repo.write(
        "src/lib.rs",
        "/// The answer to a visible page.\npub fn visible() -> u16 { 200 }\n",
    );
    sj(&repo, &["test", "WEB-002"]).assert().success();
    repo.commit("test(WEB-002): keep visible pages");

    let ledger = std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl")).unwrap();
    assert!(
        !ledger.contains("\"result\":\"failed\""),
        "a red record in:\n{ledger}"
    );

    let out = sj(&repo, &["verify"]).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        !stdout.contains("unspecified change"),
        "unspecified change line in:\n{stdout}"
    );
}

#[test]
fn loop_087_a_keep_scenario_archived_on_the_branch_still_covers_a_source_change() {
    let web = |marker: &str| {
        format!(
            "### Requirement: Visible pages\nVisible pages SHALL answer 200.\n\n\
             #### Scenario: WEB-002 {marker}A visible page answers 200\n\
             - **WHEN** a user opens a visible page\n\
             - **THEN** the answer is 200\n"
        )
    };
    // `main`: WEB-002 marked `[keep]` with no test.
    let repo = Repo::with_lib("pub fn visible() -> u16 { 200 }\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write(
        "openspec/specs/web/spec.md",
        &format!("# Web\n\n{}", web("[keep] ")),
    );
    repo.commit("chore: web");

    // The branch archives a change that keeps WEB-002, which drops the marker from `specs/`
    // (GATE-079), adds a test for it with only passed records, and edits `src/lib.rs`.
    repo.branch("feature");
    repo.write(
        "openspec/changes/archive/2026-01-01-keep-web/specs/web/spec.md",
        &format!("## MODIFIED Requirements\n\n{}", web("[keep] ")),
    );
    repo.write(
        "openspec/specs/web/spec.md",
        &format!("# Web\n\n{}", web("")),
    );
    repo.write(
        "tests/web.rs",
        "#[test]\nfn web_002_visible_page_answers_200() {\n    \
         assert_eq!(demo::visible(), 200);\n}\n",
    );
    sj(&repo, &["test", "WEB-002"]).assert().success();
    repo.write(
        "src/lib.rs",
        "/// The answer to a visible page.\npub fn visible() -> u16 { 200 }\n",
    );
    sj(&repo, &["test", "WEB-002"]).assert().success();
    repo.commit("test(WEB-002): keep visible pages");

    // The gate counts WEB-002 as kept, so it covers the change.
    sj(&repo, &["gate", "--base", "main"]).assert().success();
    let out = sj(&repo, &["verify"]).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        !stdout.contains("unspecified change"),
        "unspecified change line in:\n{stdout}"
    );
}

#[test]
fn loop_088_on_the_default_branch_a_red_run_after_a_source_edit_still_counts() {
    // `main`, strict, with `src/auth.rs`; the change is worked on `main` itself.
    let repo = Repo::with_lib("pub mod auth;\n");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nmode = \"strict\"\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n",
    );
    repo.write("src/auth.rs", &auth("let _ = ttl; true"));
    repo.commit("chore: auth");

    repo.add_change("auth", &[("AUTH-006", "Rejects expired tokens")]);
    repo.write(
        "openspec/changes/auth/tasks.md",
        "- [ ] 1.1 Reject expired tokens (AUTH-006)\n",
    );
    repo.write(
        "tests/auth.rs",
        "#[test]\nfn auth_006_rejects_expired() {\n    assert!(!demo::auth::refresh(0));\n}\n",
    );
    repo.commit("test(AUTH-006): red");

    // `src/auth.rs` is edited before the red run, then fixed and run green.
    repo.write("src/auth.rs", &auth("ttl >= 0"));
    sj(&repo, &["test", "AUTH-006"]).assert().code(1);
    repo.write("src/auth.rs", &auth("ttl > 0"));
    sj(&repo, &["test", "AUTH-006"]).assert().success();
    repo.commit("feat(AUTH-006): green");

    let out = sj(&repo, &["verify", "--fresh"]).output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        !stdout.lines().any(|l| l.starts_with("unproven AUTH-006")),
        "unproven AUTH-006 line in:\n{stdout}"
    );
    assert_eq!(stdout, "verify: ok\n");
    assert_eq!(out.status.code(), Some(0));
}
