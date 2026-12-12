//! GATE-093..094 from specjutsu/changes/gate-non-source-excluded: files excluded by the
//! project's `non_source` globs are reported, built-in non-source files are not.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

const LIB: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";

/// A repository whose project file has the given `non_source` list, on a `feature` branch.
fn repo_with_non_source(non_source: &str) -> Repo {
    let repo = Repo::with_lib(LIB);
    repo.write(
        "specjutsu.toml",
        &format!(
            "schema = 1\nspec_root = \"openspec\"\nnon_source = {non_source}\n\n[[package]]\n\
             path = \".\"\nsources = []\n\n[[package.suite]]\nrunner = \"cargo\"\n\
             tests = [\"**/*.rs\"]\n"
        ),
    );
    repo.commit("config");
    repo.branch("feature");
    repo
}

fn gate(repo: &Repo) -> Command {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(["gate", "--base", "main", "--root"])
        .arg(repo.path());
    cmd
}

#[test]
fn gate_093_excluded_files_are_listed_on_a_passing_gate() {
    let repo = repo_with_non_source(r#"["sst.config.ts", "**/sst-env.d.ts"]"#);
    repo.write("sst.config.ts", "export default {};\n");
    repo.write("sst-env.d.ts", "export {};\n");
    repo.write("apps/admin/sst-env.d.ts", "export {};\n");
    repo.commit("sst");
    gate(&repo)
        .assert()
        .success()
        .stdout(predicate::str::starts_with(
            "gate: pass — no changed scenarios to prove\n",
        ))
        .stdout(predicate::str::contains(
            "info    excluded 3 files by non_source: apps/admin/sst-env.d.ts, sst-env.d.ts, \
             sst.config.ts\n",
        ));
}

#[test]
fn gate_094_built_in_non_source_files_are_not_listed_as_excluded() {
    let repo = repo_with_non_source(r#"["**/*.md", "Cargo.toml", "infra/**"]"#);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write("README.md", "# demo\n");
    repo.write("Cargo.toml", &format!("{manifest}# edited\n"));
    repo.write("infra/main.tf", "a = 1\n");
    repo.commit("docs, manifest and infra");
    gate(&repo)
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "info    excluded 1 file by non_source: infra/main.tf\n",
        ));
}
