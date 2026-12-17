//! `sj test --affected` scenarios (specjutsu/changes/test-affected).

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

/// Each member's one test panics with a marker, so the failure list names every test that ran.
fn member(repo: &Repo, name: &str, deps: &str) {
    repo.write(
        &format!("{name}/Cargo.toml"),
        &format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{deps}"
        ),
    );
    repo.write(&format!("{name}/src/lib.rs"), "pub fn f() {}\n");
    repo.write(
        &format!("{name}/tests/t.rs"),
        &format!("#[test]\nfn {name}_runs() {{ panic!(\"ran {name}\"); }}\n"),
    );
}

/// A workspace with members `core`, `cli` (path dependency on `core`) and `web`, with
/// `Cargo.lock` committed on `main`, then a `feature` branch checked out.
fn workspace() -> Repo {
    let repo = Repo::with_lib("");
    std::fs::remove_file(repo.path().join("src/lib.rs")).unwrap();
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"core\", \"cli\", \"web\"]\nresolver = \"2\"\n",
    );
    repo.write(".gitignore", "target/\n");
    repo.write(
        "specjutsu.toml",
        "schema = 1\nspec_root = \"openspec\"\n\n[[package]]\npath = \".\"\nsources = [\"**/*.rs\"]\n\n\
         [[package.suite]]\nrunner = \"cargo\"\ntests = [\"**/tests/*.rs\"]\n",
    );
    member(&repo, "core", "");
    member(&repo, "cli", "core = { path = \"../core\" }\n");
    member(&repo, "web", "");
    let lock = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(repo.path())
        .output()
        .unwrap();
    assert!(
        lock.status.success(),
        "{}",
        String::from_utf8_lossy(&lock.stderr)
    );
    repo.commit("workspace");
    repo.branch("feature");
    repo
}

fn sj_affected(root: &std::path::Path) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg("test")
        .arg("--affected")
        .arg("--root")
        .arg(root)
        .arg("--no-ledger");
    c
}

#[test]
fn run_053_changed_crate_runs_with_its_dependents() {
    let repo = workspace();
    // Uncommitted change to core.
    repo.write("core/src/lib.rs", "pub fn f() {}\npub fn g() {}\n");
    let out = sj_affected(repo.path()).assert().get_output().clone();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        stdout.contains("affected: cli, core\n"),
        "expected `affected: cli, core`, got:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("core_runs"), "core's test ran:\n{stdout}");
    assert!(stdout.contains("cli_runs"), "cli's test ran:\n{stdout}");
    assert!(
        !stdout.contains("web_runs"),
        "web's test must not run:\n{stdout}"
    );
}

#[test]
fn run_054_root_lock_file_change_runs_the_workspace() {
    let repo = workspace();
    let lock = repo.path().join("Cargo.lock");
    let mut text = std::fs::read_to_string(&lock).unwrap();
    text.push('\n');
    std::fs::write(&lock, text).unwrap();
    repo.commit("touch lock");
    sj_affected(repo.path())
        .assert()
        .stdout(predicate::str::contains("affected: workspace\n"))
        .stdout(predicate::str::contains("core_runs"))
        .stdout(predicate::str::contains("cli_runs"))
        .stdout(predicate::str::contains("web_runs"));
}

/// A fake `pnpm` standing in for vitest: logs the folder it runs in, writes a passing report.
#[cfg(unix)]
const PNPM: &str = r#"#!/bin/sh
echo "$1 $2 $PWD" >> "$FAKE_LOG"
out=""
for a in "$@"; do
  case "$a" in --outputFile.junit=*) out="${a#--outputFile.junit=}" ;; esac
done
[ -n "$out" ] && printf '<testsuites><testsuite name="vitest"><testcase classname="src/x.test.ts" name="x"/></testsuite></testsuites>' > "$out"
exit 0
"#;

#[cfg(unix)]
fn executable(p: &std::path::Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, body).unwrap();
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn run_055_other_runner_suite_runs_only_when_its_package_changed() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "main"]);
    // A root Cargo.toml that no Cargo suite of specjutsu.toml names.
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    );
    repo.write("src/lib.rs", "pub fn f() {}\n");
    repo.write(".gitignore", "target/\nCargo.lock\n");
    let mut config = String::from("schema = 1\nspec_root = \"openspec\"\n");
    for p in ["app", "site"] {
        config.push_str(&format!(
            "\n[[package]]\npath = \"{p}\"\nsources = [\"{p}/src/**\"]\n\n\
             [[package.suite]]\nrunner = \"vitest\"\ntests = [\"{p}/src/**/*.test.ts\"]\n"
        ));
        repo.write(&format!("{p}/package.json"), "{}\n");
        repo.write(&format!("{p}/src/x.ts"), "export const x = 1\n");
        repo.write(
            &format!("{p}/src/x.test.ts"),
            "it(\"x\", () => { expect(x).toBe(1) })\n",
        );
    }
    repo.write("specjutsu.toml", &config);
    repo.write("pnpm-lock.yaml", "");
    repo.write("package.json", "{}\n");
    repo.write("openspec/specs/.gitkeep", "");
    repo.commit("base");
    repo.branch("feature");
    repo.write("app/src/x.ts", "export const x = 2\n");

    let bin = tempfile::tempdir().unwrap();
    executable(&bin.path().join("pnpm"), PNPM);
    let log = bin.path().join("calls.log");
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = sj_affected(repo.path())
        .env("PATH", path)
        .env("FAKE_LOG", &log)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let calls = std::fs::read_to_string(&log).unwrap_or_default();
    let ctx = format!(
        "stdout:\n{stdout}\nstderr:\n{}\ncalls:\n{calls}",
        String::from_utf8_lossy(&out.stderr)
    );
    let affected: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("affected:"))
        .collect();
    assert_eq!(affected, ["affected: app:vitest"], "{ctx}");
    assert!(
        calls
            .lines()
            .any(|c| c.starts_with("exec vitest") && c.ends_with("/app")),
        "app's suite must run:\n{ctx}"
    );
    assert!(
        !calls.lines().any(|c| c.ends_with("/site")),
        "site's suite must not run:\n{ctx}"
    );
}

#[test]
fn run_056_nothing_changed_runs_nothing() {
    let repo = workspace();
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["test", "--affected", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let ctx = format!(
        "stdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{ctx}");
    assert!(
        stdout
            .lines()
            .any(|l| l == "test: nothing affected since main"),
        "{ctx}"
    );
    assert!(!stdout.contains("_runs"), "no test may run:\n{ctx}");
    assert!(
        !repo.path().join(".specjutsu/ledger/runs.jsonl").exists(),
        "no ledger record may be written:\n{ctx}"
    );

    // With --json: one JSON document whose `affected` is empty, exit 0.
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["test", "--affected", "--json", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let ctx = format!(
        "stdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{ctx}");
    let doc: serde_json::Value =
        serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("one JSON document ({e}):\n{ctx}"));
    assert_eq!(doc["affected"], serde_json::json!([]), "{ctx}");
    assert!(
        !repo.path().join(".specjutsu/ledger/runs.jsonl").exists(),
        "no ledger record may be written under --json:\n{ctx}"
    );
}

#[test]
fn run_057_json_output_lists_what_is_affected() {
    let repo = workspace();
    repo.write("core/src/lib.rs", "pub fn f() {}\npub fn g() {}\n");
    let out = sj_affected(repo.path()).arg("--json").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let ctx = format!(
        "stdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !stdout.lines().any(|l| l.starts_with("affected:")),
        "no `affected:` line on stdout:\n{ctx}"
    );
    let doc: serde_json::Value =
        serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("one JSON document ({e}):\n{ctx}"));
    assert_eq!(doc["affected"], serde_json::json!(["cli", "core"]), "{ctx}");
}
