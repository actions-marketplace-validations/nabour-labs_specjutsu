//! LOOP-091 from specjutsu/changes/gate-non-source-excluded: `sj verify` lists the files
//! `non_source` left out, as the gate does, without counting them as a problem.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const LIB: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";

fn verify(repo: &Repo) -> Command {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(["verify", "--root"]).arg(repo.path());
    cmd
}

/// A branch that edits only `infra/main.tf`, with `non_source = ["infra/**"]`.
fn infra_only_branch() -> Repo {
    let repo = Repo::with_lib(LIB);
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\nnon_source = [\"infra/**\"]\n\n[[package]]\n\
         path = \".\"\nsources = []\n\n[[package.suite]]\nrunner = \"cargo\"\n\
         tests = [\"**/*.rs\"]\n",
    );
    repo.commit("config");
    repo.branch("feature");
    repo.write("infra/main.tf", "a = 1\n");
    repo.commit("infra");
    repo
}

// Each run gets its own repo: verify writes .specjutsu/ledger/gain.jsonl into the work tree,
// and a second run in the same repo would report that file as an unspecified change.
#[test]
fn loop_091_verify_lists_excluded_files_and_still_passes() {
    verify(&infra_only_branch())
        .assert()
        .code(0)
        .stdout(predicate::str::contains(
            "info    excluded 1 file by non_source: infra/main.tf\nverify: ok\n",
        ));

    let out = verify(&infra_only_branch()).arg("--json").assert().code(0);
    let json: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["excluded"], serde_json::json!(["infra/main.tf"]));
}
