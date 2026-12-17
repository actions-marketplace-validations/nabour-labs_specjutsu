//! LOOP-127..LOOP-129 from specjutsu/changes/verify-cache: every `sj verify` problem line is
//! followed by a `fix:` line that says how to fix it.
//!
//! A fake `pnpm` on PATH copies a canned JUnit report to the path `sj` asks vitest for (Unix
//! only), as in verify_cache.rs.

#![cfg(unix)]

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

/// A repo on `main` with a vitest package, then a `feature` branch whose change
/// `autorun-window` adds AUTO-007 (named by task 1.1), with `extra` appended to its spec.
fn repo(extra_spec: &str, proposal: &str) -> Repo {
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
    repo.write("openspec/changes/autorun-window/proposal.md", proposal);
    repo.write(
        "openspec/changes/autorun-window/specs/auto/spec.md",
        &format!(
            "## ADDED Requirements\n\n### Requirement: Window\nThe system SHALL hold the window.\n\n\
             #### Scenario: AUTO-007 Hold the window\n- **WHEN** x\n- **THEN** y\n{extra_spec}"
        ),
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

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Asserts the first line matching `problem` is followed immediately by `fix`.
fn assert_fix_under(out: &str, problem: impl Fn(&str) -> bool, what: &str, fix: &str) {
    let lines: Vec<&str> = out.lines().collect();
    let i = lines
        .iter()
        .position(|l| problem(l))
        .unwrap_or_else(|| panic!("no `{what}` line in:\n{out}"));
    assert_eq!(
        lines.get(i + 1).copied(),
        Some(fix),
        "the line after `{}` in:\n{out}",
        lines[i]
    );
}

#[test]
fn loop_127_an_untested_scenario_says_how_to_test_it() {
    let repo = repo("", "## Why\n\nTest.\n");
    repo.commit("change");

    let output = sj(&repo, &["verify", "autorun-window", "--fresh"]);
    assert_eq!(output.status.code(), Some(1), "verify reports problems");
    let out = stdout(&output);
    assert_fix_under(
        &out,
        |l| l == "untested AUTO-007",
        "untested AUTO-007",
        "        fix: write a test that names AUTO-007 (in its name or a spec: AUTO-007 comment), then run sj test AUTO-007",
    );
}

#[test]
fn loop_128_a_failing_test_and_an_orphan_say_how_to_fix_them() {
    let repo = repo("", "## Why\n\nTest.\n");
    repo.write(
        "app/src/window.test.ts",
        "// spec: AUTO-007\nit(\"auto_007 holds the window\", () => { expect(1).toBe(2) })\n\
         // spec: AUTO-099\nit(\"auto_099_ghost\", () => { expect(1).toBe(1) })\n",
    );
    repo.write(
        "app/report.src.xml",
        "<testsuites><testsuite name=\"src/window.test.ts\">\
         <testcase classname=\"src/window.test.ts\" name=\"auto_007 holds the window\" time=\"0.1\"><failure>red</failure></testcase>\
         <testcase classname=\"src/window.test.ts\" name=\"auto_099_ghost\" time=\"0.1\"></testcase>\
         </testsuite></testsuites>",
    );
    repo.commit("tests");

    let output = sj(&repo, &["verify", "autorun-window", "--fresh"]);
    assert_eq!(output.status.code(), Some(1), "verify reports problems");
    let out = stdout(&output);
    assert_fix_under(
        &out,
        |l| l.starts_with("failing ") && l.ends_with("  AUTO-007"),
        "failing … AUTO-007",
        "        fix: run sj test AUTO-007 to see the failure; fix the code, not the test (sj-debug if it is unexpected)",
    );
    assert_fix_under(
        &out,
        |l| l.starts_with("orphan AUTO-099 "),
        "orphan AUTO-099 …",
        "        fix: correct the ID in the test, or add scenario AUTO-099 to a spec",
    );
}

#[test]
fn loop_129_spec_check_problems_say_how_to_fix_them() {
    let repo = repo(
        "\n#### Scenario: AUTO-008 Close the window\n- **WHEN** x\n- **THEN** y\n",
        "## Why\n\nTest. [NEEDS CLARIFICATION: which window?]\n",
    );
    repo.commit("change");

    let output = sj(&repo, &["verify", "autorun-window", "--fresh"]);
    assert_eq!(output.status.code(), Some(1), "verify reports problems");
    let out = stdout(&output);
    assert_fix_under(
        &out,
        |l| l == "uncovered AUTO-008",
        "uncovered AUTO-008",
        "        fix: name AUTO-008 in a task of the change's tasks.md",
    );
    assert_fix_under(
        &out,
        |l| l.starts_with("clarify which window? ("),
        "clarify which window? (…)",
        "        fix: answer it with the user (sj-clarify), then replace the marker",
    );
}
