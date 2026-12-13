//! GATE-048..049 CLI scenarios from specjutsu/changes/migrate-ready: project and agent
//! configuration is not source. GATE-095..096 from specjutsu/changes/fix-ledger-not-source:
//! nor is specjutsu's own ledger. GATE-097..098 from
//! specjutsu/changes/fix-coverage-map-untracked: nor is its coverage map.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const LIB: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";

/// `sj gate --base main` in the repository.
fn gate(repo: &Repo) -> Command {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(["gate", "--base", "main", "--root"])
        .arg(repo.path());
    cmd
}

#[test]
fn gate_048_agent_and_project_config_changes_need_no_scenario() {
    let repo = Repo::with_lib(LIB);
    repo.branch("feature");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\nsources = []\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"**/*.rs\"]\n",
    );
    repo.write(".claude/settings.json", "{\"hooks\":{}}\n");
    repo.write(".agents/hooks.json", "{}\n");
    repo.write(".cursor/hooks.json", "{}\n");
    repo.commit("adapters");
    gate(&repo)
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — no changed scenarios to prove\n",
        ));
}

#[test]
fn gate_049_keep_a_nested_config_named_folder_is_still_source() {
    let repo = Repo::with_lib(LIB);
    repo.branch("feature");
    repo.write("src/.claude/tool.rs", "pub fn tool() {}\n");
    repo.commit("tool");
    gate(&repo)
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "unspecified change: src/.claude/tool.rs",
        ));
}

/// `sj verify --base main` in the repository.
fn verify(repo: &Repo) -> Command {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(["verify", "--base", "main", "--root"])
        .arg(repo.path());
    cmd
}

#[test]
fn gate_095_specjutsus_own_ledger_is_not_an_unspecified_change() {
    // `with_lib`'s `.gitignore` doesn't cover `.specjutsu/`, as in a repo that never ran
    // `sj adopt`.
    let repo = Repo::with_lib(LIB);
    repo.branch("feature");
    repo.write("notes.md", "# Notes\n");
    repo.commit("notes");
    for _ in 0..2 {
        verify(&repo)
            .assert()
            .success()
            .stdout(predicate::str::starts_with("verify: ok"));
    }
    assert!(repo.path().join(".specjutsu/ledger/gain.jsonl").is_file());
    let status = repo.git(&["status", "--porcelain", "--untracked-files=all"]);
    assert!(status.contains(".specjutsu/ledger/gain.jsonl"), "{status}");
    gate(&repo).assert().success();
}

#[test]
fn gate_096_keep_a_nested_ledger_named_folder_is_still_source() {
    let repo = Repo::with_lib(LIB);
    repo.branch("feature");
    repo.write("src/.specjutsu/ledger/cache.rs", "pub fn cache() {}\n");
    repo.commit("cache");
    gate(&repo)
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "unspecified change: src/.specjutsu/ledger/cache.rs",
        ));
}

#[test]
fn gate_097_the_coverage_map_is_not_an_unspecified_change() {
    let repo = Repo::with_lib(LIB);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/ledger/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\nsources = [\"**\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"**/*.rs\"]\n",
    );
    repo.commit("adopt");
    let commit = repo.git(&["rev-parse", "HEAD"]).trim().to_string();
    repo.branch("feature");
    repo.write("notes.md", "# Notes\n");
    repo.commit("notes");
    repo.write(
        ".specjutsu/coverage-map.json",
        &serde_json::json!({
            "commit": commit, "tree": "0000", "shared_lines": 0, "scenarios": {},
        })
        .to_string(),
    );
    let status = repo.git(&["status", "--porcelain", "--untracked-files=all"]);
    assert!(status.contains(".specjutsu/coverage-map.json"), "{status}");
    verify(&repo)
        .assert()
        .success()
        .stdout(predicate::str::starts_with("verify: ok"));
    gate(&repo).assert().success();
}

#[test]
fn gate_098_keep_other_files_under_specjutsu_are_still_source() {
    let repo = Repo::with_lib(LIB);
    repo.branch("feature");
    repo.write(".specjutsu/run.sh", "true\n");
    repo.write("src/coverage-map.json", "{}\n");
    repo.commit("files");
    gate(&repo)
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "unspecified change: .specjutsu/run.sh, src/coverage-map.json",
        ));
}
