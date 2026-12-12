//! CI-019 from specjutsu/changes/gate-non-source-excluded: the PR comment lists files
//! excluded by the project's `non_source` globs under an **Info** heading.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const LIB: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";

#[test]
fn ci_019_the_comment_lists_files_excluded_by_non_source() {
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

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--root"])
        .arg(repo.path())
        .args(["--base", "main", "--format", "markdown"])
        .output()
        .unwrap();
    let body = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{body}");
    let line = "- excluded 1 file by non_source: infra/main.tf\n";
    let at = body
        .find(line)
        .unwrap_or_else(|| panic!("no excluded line in:\n{body}"));
    let heading = "\n**Info**\n\n";
    let info = body
        .find(heading)
        .unwrap_or_else(|| panic!("no Info heading in:\n{body}"))
        + heading.len();
    assert!(info <= at, "{body}");
    assert!(
        !body[info..at].contains("**"),
        "excluded line is not under **Info**:\n{body}"
    );
}
