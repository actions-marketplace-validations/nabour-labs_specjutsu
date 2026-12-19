//! LEDGER-025 and LEDGER-026 (specjutsu/changes/ids-rebase): after `sj ids rebase` renumbers a
//! scenario, the ledger reader maps the moved test's earlier records to the new ID, and leaves
//! other tests' records on the old ID. The ledger itself stays append-only.

use crate::gate_id_clash::{forked, math_spec, on_main, MAIN_SPEC};
use crate::support::Repo;

use assert_cmd::Command;

const RUNS: &str = ".specjutsu/ledger/runs.jsonl";

/// One ledger line for `test` linked to `id`.
fn record(run: &str, ts: u64, tree: &str, test: &str, id: &str, result: &str) -> String {
    format!(
        "{{\"v\":1,\"run\":\"{run}\",\"ts\":{ts},\"tree\":\"{tree}\",\"test\":\"{test}\",\"ids\":[\"{id}\"],\"result\":\"{result}\"}}\n"
    )
}

/// The IDS-031 fixture: `feature`'s change `mult` adds MATH-002 Multiplies with the test
/// `math_002_multiplies`; `main` took MATH-002 Subtracts with `math_002_subtracts` after the
/// fork and is merged into `feature`. Leaves `feature` checked out.
fn renumber_fixture() -> Repo {
    let repo = forked();
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "tests/mult.rs",
        "#[test]\nfn math_002_multiplies() {\n    assert_eq!(2 * 3, 6);\n}\n",
    );
    repo.commit("spec: propose mult");
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "tests/sub.rs",
            "#[test]\nfn math_002_subtracts() {\n    assert_eq!(5 - 3, 2);\n}\n",
        );
    });
    repo.git(&["merge", "-q", "--no-edit", "main"]);
    repo
}

/// `sj ids rebase --base main`, asserting it renumbered MATH-002 to MATH-003.
fn rebase(repo: &Repo) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "rebase", "--base", "main", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(
        stdout
            .lines()
            .any(|l| l == "renumbered MATH-002 to MATH-003 (Multiplies)"),
        "{stdout}\n{stderr}"
    );
}

/// `sj ledger <id>` stdout.
fn ledger(repo: &Repo, id: &str) -> String {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ledger", id, "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn read_runs(repo: &Repo) -> String {
    std::fs::read_to_string(repo.path().join(RUNS)).unwrap()
}

#[test]
fn ledger_025_red_before_green_survives_a_renumber() {
    let repo = renumber_fixture();
    let before = record("r1", 1, "A", "math_002_multiplies", "MATH-002", "failed")
        + &record("r2", 2, "B", "math_002_multiplies", "MATH-002", "passed");
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    assert_eq!(
        ledger(&repo, "MATH-003"),
        "ledger: 1 scenario, 1 proven red-before-green\nproven  MATH-003  latest passed\n",
        "ledger:\n{after}"
    );
}

#[test]
fn ledger_026_other_tests_records_keep_the_old_id() {
    let repo = renumber_fixture();
    let before = record("r1", 1, "A", "math_002_multiplies", "MATH-002", "failed")
        + &record("r2", 2, "B", "math_002_multiplies", "MATH-002", "passed")
        + &record("r3", 3, "B", "math_002_subtracts", "MATH-002", "failed");
    repo.write(RUNS, &before);

    rebase(&repo);

    let after = read_runs(&repo);
    assert!(
        after.starts_with(&before),
        "the ledger's earlier records changed:\nbefore:\n{before}\nafter:\n{after}"
    );
    // Only `math_002_subtracts`'s failed record is left on MATH-002: open, latest failed.
    assert_eq!(
        ledger(&repo, "MATH-002"),
        "ledger: 1 scenario, 0 proven red-before-green\nopen    MATH-002  latest failed\n",
        "ledger:\n{after}"
    );
    // MATH-003 has the moved test's red then green; carrying over the later failed record
    // would make its latest `failed`.
    assert_eq!(
        ledger(&repo, "MATH-003"),
        "ledger: 1 scenario, 1 proven red-before-green\nproven  MATH-003  latest passed\n",
        "ledger:\n{after}"
    );
}
