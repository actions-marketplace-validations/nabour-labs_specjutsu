//! LOOP-226..229 (specjutsu/changes/report-unarchived-change): `sj verify` warns about an open
//! change whose tasks are all checked, in the text report and in `--json`, and never fails on it.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const PACKAGE: &str = "[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                       [[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

const LOGIN_OLD: &str = "pub fn login() -> u16 {\n    0\n}\n";
const LOGIN_NEW: &str = "pub fn login() -> u16 {\n    200\n}\n";

const WARN: &str = "warn    unarchived add-login (2/2 tasks done)";
const FIX: &str = "        fix: once the final review approves, run sj spec archive add-login";

const TWO_OF_TWO: &str =
    "# Tasks\n\n- [x] 1.1 Redirect (AUTH-005)\n- [x] 1.2 Callback (AUTH-006)\n";
const ONE_OF_TWO: &str =
    "# Tasks\n\n- [x] 1.1 Redirect (AUTH-005)\n- [ ] 1.2 Callback (AUTH-006)\n";

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-19");
    c
}

struct Out {
    code: Option<i32>,
    stdout: String,
    /// stdout then stderr.
    all: String,
}

fn run(root: &Path, args: &[&str]) -> Out {
    let out = sj(root, args).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    Out {
        code: out.status.code(),
        stdout,
        all,
    }
}

/// `sj verify` re-running every test, so no `info    cached` line stands between the report's
/// lines.
fn verify(root: &Path, extra: &[&str]) -> Out {
    let mut args = vec!["verify", "--fresh"];
    args.extend_from_slice(extra);
    run(root, &args)
}

impl Out {
    /// The lines of stdout that mention `unarchived`.
    fn unarchived_lines(&self) -> Vec<&str> {
        self.stdout
            .lines()
            .filter(|l| l.contains("unarchived"))
            .collect()
    }
}

/// A change to write: its name, its scenario IDs and its `tasks.md`.
struct Change<'a> {
    name: &'a str,
    scenarios: &'a [&'a str],
    tasks: &'a str,
}

fn write_change(repo: &Repo, c: &Change) {
    let dir = format!("openspec/changes/{}", c.name);
    repo.write(
        &format!("{dir}/proposal.md"),
        &format!(
            "## Why\n\nReason for {}.\n\n## What Changes\n\n- Something.\n",
            c.name
        ),
    );
    let mut delta = String::from(
        "## ADDED Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n",
    );
    for id in c.scenarios {
        delta.push_str(&format!(
            "#### Scenario: {id} Scenario {id}\n- **WHEN** the user logs in\n- **THEN** the status is 200\n\n"
        ));
    }
    repo.write(&format!("{dir}/specs/{}/spec.md", c.name), &delta);
    repo.write(&format!("{dir}/tasks.md"), c.tasks);
}

/// The tests for `ids`, each asserting `demo::login()` is 200.
fn tests_for(ids: &[&str]) -> String {
    ids.iter()
        .map(|id| {
            format!(
                "#[test]\nfn {}_logs_in() {{\n    assert_eq!(demo::login(), 200);\n}}\n\n",
                id.to_lowercase().replace('-', "_")
            )
        })
        .collect()
}

/// A repo on `main` in `mode` whose `login` returns 0.
fn main_repo(mode: &str) -> Repo {
    let repo = Repo::with_lib(LOGIN_OLD);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write(
        "specjutsu.toml",
        &format!("schema = 1\nmode = \"{mode}\"\n\n{PACKAGE}"),
    );
    repo.commit("config");
    repo
}

/// Write `changes` (approved) with tests that fail on the old `login`, record red, then make them
/// pass and record green, so every scenario of the changes is proven.
fn prove(repo: &Repo, changes: &[Change]) {
    let mut ids: Vec<&str> = Vec::new();
    for c in changes {
        write_change(repo, c);
        sj(repo.path(), &["spec", "approve", c.name])
            .assert()
            .success();
        ids.extend(c.scenarios);
    }
    repo.write("tests/login.rs", &tests_for(&ids));
    repo.commit("red");
    sj(repo.path(), &["test"]).assert().code(1);
    repo.write("src/lib.rs", LOGIN_NEW);
    repo.commit("green");
    sj(repo.path(), &["test"]).assert().success();
}

/// A `feature` branch of `main_repo(mode)` that adds `changes`, all proven.
fn feature(mode: &str, changes: &[Change]) -> Repo {
    let repo = main_repo(mode);
    repo.branch("feature");
    prove(&repo, changes);
    repo
}

fn finished_login(mode: &str) -> Repo {
    feature(
        mode,
        &[Change {
            name: "add-login",
            scenarios: &["AUTH-005", "AUTH-006"],
            tasks: TWO_OF_TWO,
        }],
    )
}

#[test]
fn loop_226_a_finished_change_is_a_warning_not_a_problem() {
    for mode in ["advisory", "guided", "strict"] {
        let repo = finished_login(mode);
        let out = verify(repo.path(), &["add-login"]);
        let lines: Vec<&str> = out.stdout.lines().collect();
        let warn = lines
            .iter()
            .position(|l| *l == WARN)
            .unwrap_or_else(|| panic!("{mode}: no `{WARN}` line on stdout:\n{}", out.all));
        assert_eq!(
            lines.get(warn + 1).copied(),
            Some(FIX),
            "{mode}: {}",
            out.all
        );
        let ok = lines
            .iter()
            .position(|l| *l == "verify: ok")
            .unwrap_or_else(|| panic!("{mode}: no `verify: ok` line on stdout:\n{}", out.all));
        assert!(
            ok > warn + 1,
            "{mode}: `verify: ok` not after the fix:\n{}",
            out.all
        );
        assert_eq!(out.code, Some(0), "{mode}: {}", out.all);
    }
}

#[test]
fn loop_227_only_finished_changes_among_those_checked_are_warned_about() {
    let repo = feature(
        "guided",
        &[
            Change {
                name: "add-login",
                scenarios: &["AUTH-005", "AUTH-006"],
                tasks: ONE_OF_TWO,
            },
            Change {
                name: "add-search",
                scenarios: &["SRCH-001", "SRCH-002"],
                tasks: "# Tasks\n\n- [x] 1.1 Index (SRCH-001)\n- [x] 1.2 Query (SRCH-002)\n",
            },
        ],
    );

    let out = verify(repo.path(), &[]);
    assert_eq!(
        out.unarchived_lines(),
        ["warn    unarchived add-search (2/2 tasks done)"],
        "{}",
        out.all
    );

    let out = verify(repo.path(), &["add-login"]);
    assert!(
        !out.all.lines().any(|l| l.contains("unarchived")),
        "`sj verify add-login` mentions `unarchived`:\n{}",
        out.all
    );
}

#[test]
fn loop_228_a_leftover_on_the_default_branch_is_still_warned_about() {
    const LINE: &str = "warn    unarchived old-search (2/2 tasks done)";
    // `main` holds `old-search` with 2 of 2 checked, its tests passing and proven.
    let repo = main_repo("guided");
    prove(
        &repo,
        &[Change {
            name: "old-search",
            scenarios: &["SRCH-001", "SRCH-002"],
            tasks: "# Tasks\n\n- [x] 1.1 Index (SRCH-001)\n- [x] 1.2 Query (SRCH-002)\n",
        }],
    );

    // `feature` edits only `README.md`.
    repo.branch("feature");
    repo.write("README.md", "# demo\n");
    repo.commit("docs: readme");

    let out = verify(repo.path(), &[]);
    assert!(
        out.stdout.lines().any(|l| l == LINE),
        "no `{LINE}` line on stdout:\n{}",
        out.all
    );
}

#[test]
fn loop_229_the_json_report_lists_unarchived_changes() {
    let repo = finished_login("guided");

    let out = verify(repo.path(), &["--json"]);
    let json: serde_json::Value =
        serde_json::from_str(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", out.all));
    assert_eq!(json["ok"], true, "{json}");
    assert_eq!(
        json["unarchived"],
        serde_json::json!([{
            "kind": "unarchived",
            "change": "add-login",
            "message": "unarchived add-login (2/2 tasks done)",
            "hint": "once the final review approves, run sj spec archive add-login",
        }]),
        "{json}"
    );

    sj(repo.path(), &["spec", "archive", "add-login"])
        .assert()
        .success();
    repo.commit("spec: archive add-login");
    let out = verify(repo.path(), &["--json"]);
    let json: serde_json::Value =
        serde_json::from_str(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", out.all));
    assert!(
        json.get("unarchived").is_none(),
        "`unarchived` key after the archive: {json}"
    );
}
