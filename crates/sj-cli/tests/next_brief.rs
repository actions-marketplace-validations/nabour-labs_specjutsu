//! `sj next --task` and `sj next --brief` (specjutsu/changes/apply-briefs).

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

/// The scenario text of AUTO-007 and AUTO-008, distinct so a brief shows which one it carries.
const AUTO_007: &str = "#### Scenario: AUTO-007 Hold the window\n\
     - **WHEN** a run starts inside the window\n\
     - **THEN** the window stays held for 30 minutes\n";
const AUTO_008: &str = "#### Scenario: AUTO-008 Release the window\n\
     - **WHEN** the run finishes early\n\
     - **THEN** the window is released within 5 seconds\n";

/// A git repo on `main` with a specjutsu project, then a `feature` branch with the open change
/// `autorun-window`: tasks 1.1 (AUTO-007) and 1.2 (AUTO-008), both open.
fn repo() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    repo.write(".gitignore", ".specjutsu/\nhome/\n");
    repo.write("specjutsu.toml", "schema = 1\nmode = \"guided\"\n");
    repo.write("specjutsu/specs/.gitkeep", "");
    repo.commit("init");

    repo.branch("feature");
    repo.write(
        "specjutsu/changes/autorun-window/proposal.md",
        "## Why\n\nHold the autorun window.\n",
    );
    repo.write(
        "specjutsu/changes/autorun-window/specs/auto/spec.md",
        &format!(
            "## ADDED Requirements\n\n### Requirement: Window\nThe system SHALL hold the window.\n\n\
             {AUTO_007}\n{AUTO_008}"
        ),
    );
    repo.write(
        "specjutsu/changes/autorun-window/tasks.md",
        "# Tasks\n\n## 1. Window\n\n\
         - [ ] 1.1 Hold the window (AUTO-007)\n\
         - [ ] 1.2 Release the window (AUTO-008)\n",
    );
    repo.commit("propose autorun-window");
    repo
}

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .current_dir(repo.path())
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("HOME", repo.path().join("home"))
        .args(args)
        .output()
        .unwrap()
}

// spec: LOOP-131
#[test]
fn loop_131_sj_next_task_picks_the_task() {
    let repo = repo();

    let out = sj(&repo, &["next", "autorun-window", "--task", "1.2"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        stdout.lines().any(|l| l.starts_with("task 1.2 ")),
        "no line starting `task 1.2 `:\n{stdout}"
    );
    for line in AUTO_008.lines() {
        assert!(
            stdout.contains(line),
            "missing AUTO-008 text {line:?}:\n{stdout}"
        );
    }
    assert!(
        !stdout.contains("AUTO-007"),
        "AUTO-007 in the output:\n{stdout}"
    );
    for line in AUTO_007.lines().skip(1) {
        assert!(
            !stdout.contains(line),
            "AUTO-007 text {line:?} in the output:\n{stdout}"
        );
    }

    let out = sj(&repo, &["next", "autorun-window", "--task", "9.9"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr:\n{stderr}");
    assert!(
        stderr
            .lines()
            .any(|l| l == "sj: autorun-window has no open task 9.9"),
        "stderr:\n{stderr}"
    );
}
