//! `sj test --affected` scenarios (specjutsu/changes/test-affected).

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use predicates::prelude::*;
use support::Repo;

/// One target dir shared by every fixture in this file, so the tiny crates build once.
fn target_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("sj-test-affected-target")
}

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
        .arg("--no-ledger")
        .env("CARGO_TARGET_DIR", target_dir());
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
