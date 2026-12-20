//! CONF CLI scenarios from specjutsu/changes/orchestrate-settings: the `[orchestrate]` table.

use crate::support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

// spec: CONF-080
#[test]
fn conf_080_an_unknown_orchestrate_key_is_an_error() {
    let repo = Repo::with_lib("");
    repo.write(
        "specjutsu.toml",
        "schema = 1\n\n[orchestrate]\nparallel = 2\n",
    );
    Command::cargo_bin("sj")
        .unwrap()
        .args(["trace", "--root"])
        .arg(repo.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("specjutsu.toml"))
        .stderr(predicate::str::contains("orchestrate.parallel"))
        .stderr(predicate::str::contains("unknown key"));
}
