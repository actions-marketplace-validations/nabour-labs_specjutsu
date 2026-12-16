//! LOOP-122..LOOP-126 from specjutsu/changes/verify-cache: `sj verify` reuses a scenario's
//! latest passing run when the work tree is unchanged, and `--fresh` turns that off.
//!
//! A fake `pnpm` on PATH logs each call to `app/pnpm.log` and copies a canned JUnit report to
//! the path `sj` asks vitest for, so whether a test ran is visible (Unix only). The report and
//! the log are git-ignored, so swapping the report leaves the work tree's hash unchanged.

#![cfg(unix)]

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const CACHED: &str =
    "info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)";

const HOLDS: &str = "auto_007 holds the window";
const SHARES: &str = "auto_007 shares the window";

const TEST_FILE: &str =
    "// spec: AUTO-007\nit(\"auto_007 holds the window\", () => { expect(1 + 1).toBe(2) })\n";

/// AUTO-007 has two tests; the second is shared with AUTO-008.
const TWO_TESTS: &str = "// spec: AUTO-007\n\
     it(\"auto_007 holds the window\", () => { expect(1 + 1).toBe(2) })\n\
     // spec: AUTO-007, AUTO-008\n\
     it(\"auto_007 shares the window\", () => { expect(1 + 1).toBe(2) })\n";

/// A JUnit report with one testcase per `(name, failed)`.
fn report(cases: &[(&str, bool)]) -> String {
    let mut s = String::from("<testsuites><testsuite name=\"src/window.test.ts\">");
    for (name, failed) in cases {
        let body = if *failed {
            "<failure>red</failure>"
        } else {
            ""
        };
        s.push_str(&format!(
            "<testcase classname=\"src/window.test.ts\" name=\"{name}\" time=\"0.1\">{body}</testcase>"
        ));
    }
    s.push_str("</testsuite></testsuites>");
    s
}

/// A repo on `main` with a vitest package, then a `feature` branch whose change
/// `autorun-window` adds AUTO-007, not yet tested.
fn repo() -> Repo {
    use std::os::unix::fs::PermissionsExt;

    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(
        ".gitignore",
        ".specjutsu/\nfakebin/\napp/report.src.xml\napp/pnpm.log\n",
    );
    repo.write(
        "specjutsu.toml",
        "schema = 1\n\n[[package]]\npath = \"app\"\n\
         sources = [\"app/src/**\"]\n\n[[package.suite]]\nrunner = \"vitest\"\n\
         tests = [\"app/src/**/*.test.ts\"]\n",
    );
    repo.write("pnpm-lock.yaml", "");
    repo.write("app/src/window.ts", "export const open = 1;\n");
    let bin = repo.path().join("fakebin");
    std::fs::create_dir_all(&bin).unwrap();
    let pnpm = bin.join("pnpm");
    std::fs::write(
        &pnpm,
        "#!/bin/sh\necho \"$*\" >> pnpm.log\nfor a in \"$@\"; do\n  case \"$a\" in --outputFile.junit=*) cp report.src.xml \"${a#--outputFile.junit=}\" ;; esac\ndone\n",
    )
    .unwrap();
    std::fs::set_permissions(&pnpm, std::fs::Permissions::from_mode(0o755)).unwrap();
    repo.commit("init");

    repo.branch("feature");
    repo.write(
        "openspec/changes/autorun-window/proposal.md",
        "## Why\n\nTest.\n",
    );
    repo.write(
        "openspec/changes/autorun-window/specs/auto/spec.md",
        "## ADDED Requirements\n\n### Requirement: Window\nThe system SHALL hold the window.\n\n\
         #### Scenario: AUTO-007 Hold the window\n- **WHEN** x\n- **THEN** y\n",
    );
    repo.write(
        "openspec/changes/autorun-window/tasks.md",
        "- [ ] 1.1 Hold the window (AUTO-007)\n",
    );
    repo
}

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .env(
            "PATH",
            format!(
                "{}:{}",
                repo.path().join("fakebin").display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .output()
        .unwrap()
}

/// Record AUTO-007 red, then green on a later tree, with `test_file` and the tests `names`.
fn prove(repo: &Repo, test_file: &str, names: &[&str]) {
    repo.write("app/src/window.test.ts", test_file);
    let red: Vec<(&str, bool)> = names.iter().map(|n| (*n, true)).collect();
    repo.write("app/report.src.xml", &report(&red));
    repo.commit("red");
    assert_eq!(sj(repo, &["test", "AUTO-007"]).status.code(), Some(1));
    repo.write("app/src/window.ts", "export const open = 2;\n");
    let green: Vec<(&str, bool)> = names.iter().map(|n| (*n, false)).collect();
    repo.write("app/report.src.xml", &report(&green));
    repo.commit("green");
    let out = sj(repo, &["test", "AUTO-007"]);
    assert!(out.status.success(), "{out:?}");
}

fn ledger(repo: &Repo) -> Vec<serde_json::Value> {
    std::fs::read_to_string(repo.path().join(".specjutsu/ledger/runs.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// The fake runner's calls so far.
fn runner_calls(repo: &Repo) -> Vec<String> {
    std::fs::read_to_string(repo.path().join("app/pnpm.log"))
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Verify once so AUTO-007's last run is a passing verify run, then check a second verify
/// reuses it: the precondition that makes a missing `cached` line later mean something.
fn verify_until_cached(repo: &Repo) {
    let out = sj(repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");
    let out = sj(repo, &["verify", "autorun-window"]);
    assert!(stdout(&out).contains(CACHED), "{out:?}");
}

#[test]
fn loop_122_verify_reuses_a_passing_run_on_the_same_tree() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(stdout(&out), format!("{CACHED}\nverify: ok\n"));
    assert_eq!(ledger(&repo).len(), records, "no new ledger record");
    assert_eq!(runner_calls(&repo).len(), calls, "no test ran");
}

#[test]
fn loop_123_a_changed_file_runs_the_scenario_again() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    verify_until_cached(&repo);
    let before = ledger(&repo);
    let old_tree = before.last().unwrap()["tree"].clone();
    let calls = runner_calls(&repo).len();

    repo.write("app/src/window.ts", "export const open = 3;\n");
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(runner_calls(&repo).len() > calls, "AUTO-007's test ran");
    let after = ledger(&repo);
    let new: Vec<_> = after[before.len()..]
        .iter()
        .filter(|r| r["ids"].as_array().unwrap().iter().any(|i| i == "AUTO-007"))
        .collect();
    assert_eq!(new.len(), 1, "one new record for AUTO-007: {after:?}");
    assert_ne!(new[0]["tree"], old_tree, "the record has the new tree hash");
}

#[test]
fn loop_124_a_failing_run_is_never_reused() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    verify_until_cached(&repo);
    // The latest run, on the same tree, fails.
    repo.write("app/report.src.xml", &report(&[(HOLDS, true)]));
    assert_eq!(sj(&repo, &["test", "AUTO-007"]).status.code(), Some(1));
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(
        runner_calls(&repo).len() > calls,
        "AUTO-007's test ran again"
    );
    let after = ledger(&repo);
    assert!(
        after[records..].iter().any(|r| r["ids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i == "AUTO-007")),
        "a new record for AUTO-007: {after:?}"
    );
}

#[test]
fn loop_125_a_run_that_missed_a_linked_test_is_not_reused() {
    let repo = repo();
    repo.write(
        "openspec/specs/auto/spec.md",
        "## Requirements\n\n### Requirement: Share\nThe system SHALL share the window.\n\n\
         #### Scenario: AUTO-008 Share the window\n- **WHEN** x\n- **THEN** y\n",
    );
    prove(&repo, TWO_TESTS, &[HOLDS, SHARES]);
    verify_until_cached(&repo);
    // AUTO-008's run on the same tree runs only the test it shares with AUTO-007.
    repo.write("app/report.src.xml", &report(&[(SHARES, false)]));
    let out = sj(&repo, &["test", "AUTO-008"]);
    assert!(out.status.success(), "{out:?}");
    let latest = ledger(&repo);
    assert_eq!(
        latest.last().unwrap()["test"],
        format!("app/src/window.test.ts::{SHARES}")
    );
    let calls = runner_calls(&repo).len();

    repo.write(
        "app/report.src.xml",
        &report(&[(HOLDS, false), (SHARES, false)]),
    );
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    let new_calls = &runner_calls(&repo)[calls..];
    assert!(
        new_calls.iter().any(|c| c.contains(HOLDS)),
        "AUTO-007's tests ran: {new_calls:?}"
    );
}

#[test]
fn loop_126_fresh_runs_every_scenario() {
    let repo = repo();
    prove(&repo, TEST_FILE, &[HOLDS]);
    let out = sj(&repo, &["verify", "autorun-window"]);
    assert!(out.status.success(), "{out:?}");

    let out = sj(&repo, &["verify", "autorun-window", "--json"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["cached"], serde_json::json!(["AUTO-007"]), "{json}");
    let records = ledger(&repo).len();
    let calls = runner_calls(&repo).len();

    let out = sj(&repo, &["verify", "autorun-window", "--fresh"]);
    assert!(out.status.success(), "{out:?}");
    assert!(!stdout(&out).contains("cached"), "{out:?}");
    assert!(runner_calls(&repo).len() > calls, "AUTO-007's test ran");
    let after = ledger(&repo);
    assert!(
        after[records..].iter().any(|r| r["ids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i == "AUTO-007")),
        "a new record for AUTO-007: {after:?}"
    );
}
