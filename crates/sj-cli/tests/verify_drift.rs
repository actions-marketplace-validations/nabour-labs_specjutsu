//! LOOP-104 from specjutsu/changes/verify-runs-audit-and-drift: `sj verify` reports drift the
//! way the gate does.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const ADD_BUG: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
const ADD_OK: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
const ADD_TEST: &str = "#[test]\nfn math_001_adds() { assert_eq!(demo::add(2, 2), 4); }\n";
const AUTH_SPEC: &str = "## Requirements\n\n### Requirement: Auth\nThe system SHALL authenticate.\n\n#### Scenario: AUTH-003 Reject an expired token\n- **WHEN** the token is old\n- **THEN** the response is 401\n";
const AUTH_TEST: &str = "#[test]\nfn auth_003_rejects_expired() { assert_eq!(1 + 1, 2); }\n";
const CONFIG: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"**/*.rs\"]\n\n[[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

fn auth_rs(edit_line_15: bool) -> String {
    (1..=40)
        .map(|n| {
            if edit_line_15 && n == 15 {
                "// expiry is now 48 hours\n".to_string()
            } else {
                format!("// auth line {n}\n")
            }
        })
        .collect()
}

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .output()
        .unwrap()
}

/// `main`: a buggy `add`, AUTH-003 with its test and `src/auth.rs`. `feature` has a coverage
/// map built on `main` in which AUTH-003 owns `src/auth.rs` 10–30, and the change `math`,
/// which proves MATH-001 red, then green, and also edits line 15 of `src/auth.rs`.
fn math_proven_touching_auth() -> Repo {
    let repo = Repo::with_lib(ADD_BUG);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", CONFIG);
    repo.write("openspec/specs/auth/spec.md", AUTH_SPEC);
    repo.write("tests/auth.rs", AUTH_TEST);
    repo.write("src/auth.rs", &auth_rs(false));
    repo.commit("auth");
    let commit = repo.git(&["rev-parse", "HEAD"]).trim().to_string();
    repo.branch("feature");
    repo.write(
        ".specjutsu/coverage-map.json",
        &serde_json::json!({
            "commit": commit,
            "tree": "0000",
            "shared_lines": 0,
            "scenarios": { "AUTH-003": { "src/auth.rs": [[10, 30]] } },
        })
        .to_string(),
    );
    repo.add_change("math", &[("MATH-001", "Add")]);
    repo.write(
        "openspec/changes/math/tasks.md",
        "- [ ] 1.1 Add (MATH-001)\n",
    );
    repo.write("tests/add.rs", ADD_TEST);
    repo.commit("test(MATH-001): red");
    assert_eq!(sj(&repo, &["test", "MATH-001"]).status.code(), Some(1));
    repo.write("src/lib.rs", ADD_OK);
    repo.write("src/auth.rs", &auth_rs(true));
    repo.commit("feat(MATH-001): green");
    let out = sj(&repo, &["test", "MATH-001"]);
    assert!(out.status.success(), "{out:?}");
    repo
}

#[test]
fn loop_104_verify_reports_drift_the_way_the_gate_does() {
    let repo = math_proven_touching_auth();

    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let warn = lines
        .iter()
        .position(|l| l.starts_with("warn    code-drift AUTH-003 "));
    let ok = lines.iter().position(|l| *l == "verify: ok");
    assert!(warn.is_some() && ok.is_some() && warn < ok, "{stdout}");
    assert_eq!(out.status.code(), Some(0), "{stdout}");

    repo.write(
        "specjutsu.toml",
        &format!("{CONFIG}\n[drift]\nfail = true\n"),
    );
    repo.commit("chore: drift fails");
    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout
            .lines()
            .any(|l| l == "code-drift AUTH-003 src/auth.rs:15"),
        "{stdout}"
    );
    assert!(!stdout.contains("verify: ok"), "{stdout}");
    assert_eq!(out.status.code(), Some(1), "{stdout}");
}
