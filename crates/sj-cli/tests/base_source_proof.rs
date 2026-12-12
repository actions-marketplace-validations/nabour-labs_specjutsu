//! LOOP-080 (specjutsu/changes/prove-red-against-base-source): `sj verify` counts an `sj test`
//! red run only when the branch's changed source files still matched the merge-base.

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

#[test]
fn loop_080_a_red_run_after_the_source_changed_does_not_prove_an_added_scenario() {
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
    repo.write(
        "openspec/changes/auth/tasks.md",
        "- [ ] 1.1 Reject expired tokens (AUTH-006)\n- [ ] 1.2 Reject negative lifetimes (AUTH-007)\n",
    );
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
    sj(&repo, &["verify"])
        .assert()
        .success()
        .stdout("verify: ok\n");
}

#[test]
fn loop_085_a_red_run_whose_tree_is_gone_does_not_count() {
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

    // The red record's tree is gone: rewrite it to a well-formed hash no object has.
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
    let gone = "0123456789abcdef0123456789abcdef01234567";
    std::fs::write(&runs, ledger.replace(tree, gone)).unwrap();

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
        .position(|l| *l == "unproven AUTH-006 (red run's tree is gone)")
        .unwrap_or_else(|| panic!("no unproven AUTH-006 line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: run sj gate --base main")),
        "no fix line after the unproven line in:\n{out}"
    );
}
