//! CONF-064, CONF-065 from specjutsu/changes/language-neutral-test-discovery: `sj doctor`
//! rejects a bad `test_pattern`.

use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;

/// A project whose only package is `package`, holding one suite.
fn project(package: &str, suite: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("specjutsu.toml"),
        format!(
            "schema = 1\n\n[[package]]\npath = \"{package}\"\nsources = []\n\n\
             [[package.suite]]\n{suite}"
        ),
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("specjutsu/specs")).unwrap();
    std::fs::create_dir_all(dir.path().join("specjutsu/changes")).unwrap();
    dir
}

fn doctor(root: &Path) -> Command {
    let mut cmd = Command::cargo_bin("sj").unwrap();
    cmd.args(["doctor", "--root"]).arg(root);
    cmd
}

#[test]
fn conf_064_a_test_pattern_without_one_capture_group_is_rejected() {
    let dir = project(
        "go/sdk",
        "runner = \"junit\"\ntests = []\ncommand = \"go test ./...\"\n\
         report = \"report.xml\"\ntest_pattern = 'func Test\\w+'\n",
    );
    doctor(dir.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains("go/sdk"))
        .stdout(predicate::str::contains(
            "`test_pattern` needs exactly one capture group",
        ));
}

#[test]
fn conf_065_test_pattern_is_only_for_junit_suites() {
    let dir = project(
        "apps/api",
        "runner = \"vitest\"\ntests = []\ntest_pattern = '^it\\(\"(.+)\"'\n",
    );
    doctor(dir.path())
        .assert()
        .code(1)
        .stdout(predicate::str::contains("apps/api"))
        .stdout(predicate::str::contains(
            "`test_pattern` is only for the junit runner",
        ));
}
