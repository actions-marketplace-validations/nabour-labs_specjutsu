//! LOOP-109 from specjutsu/changes/verify-builds-scenario-targets: `sj verify` builds every
//! test target once and names a test file that fails to compile, even one the change doesn't use.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const ADD_BUG: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
const ADD_OK: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
const FOO_TEST: &str = "#[test]\nfn foo_001_adds() { assert_eq!(demo::add(2, 2), 4); }\n";
const BROKEN_TEST: &str =
    "#[test]\nfn unrelated() { let x: i32 = \"not a number\"; assert_eq!(x, 1); }\n";
const CONFIG: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"**/*.rs\"]\n\n[[package.suite]]\nrunner = \"cargo\"\ntests = [\"tests/**/*.rs\"]\n";

fn sj(repo: &Repo, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(args)
        .arg("--root")
        .arg(repo.path())
        .output()
        .unwrap()
}

#[test]
fn loop_109_verify_names_a_broken_test_file_the_change_does_not_use() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", CONFIG);
    repo.commit("config");
    repo.branch("feature");
    repo.add_change("foo", &[("FOO-001", "Add")]);
    repo.write("openspec/changes/foo/tasks.md", "- [ ] 1.1 Add (FOO-001)\n");
    repo.write("tests/a.rs", FOO_TEST);
    repo.commit("test(FOO-001): red");
    assert_eq!(sj(&repo, &["test", "FOO-001"]).status.code(), Some(1));
    repo.write("src/lib.rs", ADD_OK);
    repo.commit("feat(FOO-001): green");
    let out = sj(&repo, &["test", "FOO-001"]);
    assert!(out.status.success(), "{out:?}");
    repo.write("tests/b.rs", BROKEN_TEST);
    repo.commit("chore: an unrelated test that does not compile");

    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout
            .lines()
            .any(|l| l.trim() == "build-failed tests/b.rs"),
        "{stdout}"
    );
    assert!(!stdout.contains("verify: ok"), "{stdout}");
}

const WS_CONFIG: &str = "schema = 1\n\n[[package]]\npath = \"crates/x\"\nsources = [\"crates/x/**/*.rs\"]\n\n[[package.suite]]\nrunner = \"cargo\"\ntests = [\"crates/x/tests/**/*.rs\"]\n\n[[package]]\npath = \"crates/y\"\nsources = [\"crates/y/**/*.rs\"]\n\n[[package.suite]]\nrunner = \"cargo\"\ntests = [\"crates/y/tests/**/*.rs\"]\n";

fn member_toml(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
}

#[test]
fn loop_110_names_a_workspace_members_broken_test_file_from_the_root() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.git(&["rm", "-q", "src/lib.rs"]);
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/x\", \"crates/y\"]\nresolver = \"2\"\n",
    );
    repo.write("crates/x/Cargo.toml", &member_toml("x"));
    repo.write("crates/x/src/lib.rs", "pub fn one() -> i32 { 1 }\n");
    repo.write("crates/y/Cargo.toml", &member_toml("y"));
    repo.write("crates/y/src/lib.rs", ADD_BUG);
    repo.write("specjutsu.toml", WS_CONFIG);
    repo.commit("workspace");
    repo.branch("feature");
    repo.add_change("foo", &[("FOO-001", "Add")]);
    repo.write("openspec/changes/foo/tasks.md", "- [ ] 1.1 Add (FOO-001)\n");
    repo.write(
        "crates/y/tests/a.rs",
        "#[test]\nfn foo_001_adds() { assert_eq!(y::add(2, 2), 4); }\n",
    );
    repo.commit("test(FOO-001): red");
    assert_eq!(sj(&repo, &["test", "FOO-001"]).status.code(), Some(1));
    repo.write("crates/y/src/lib.rs", ADD_OK);
    repo.commit("feat(FOO-001): green");
    let out = sj(&repo, &["test", "FOO-001"]);
    assert!(out.status.success(), "{out:?}");
    repo.write("crates/x/tests/b.rs", BROKEN_TEST);
    repo.commit("chore: a member test that does not compile");

    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let build_failed: Vec<&str> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("build-failed"))
        .collect();
    assert_eq!(
        build_failed,
        ["build-failed crates/x/tests/b.rs"],
        "{stdout}"
    );
    assert!(
        !stdout.lines().any(|l| l.trim().starts_with("untested")),
        "{stdout}"
    );
    assert!(!stdout.contains("verify: ok"), "{stdout}");
}

#[test]
fn loop_111_a_failed_build_with_no_file_location_is_still_a_problem() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    repo.write("specjutsu.toml", CONFIG);
    repo.commit("config");
    repo.branch("feature");
    repo.add_change("foo", &[("FOO-001", "Add")]);
    repo.write("openspec/changes/foo/tasks.md", "- [ ] 1.1 Add (FOO-001)\n");
    repo.write("tests/a.rs", FOO_TEST);
    repo.commit("test(FOO-001): red");
    assert_eq!(sj(&repo, &["test", "FOO-001"]).status.code(), Some(1));
    repo.write("src/lib.rs", ADD_OK);
    repo.commit("feat(FOO-001): green");
    let out = sj(&repo, &["test", "FOO-001"]);
    assert!(out.status.success(), "{out:?}");
    // A build script that panics: cargo fails with no `-->` location on any version.
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\nbuild = \"build.rs\"\n\n[workspace]\n",
    );
    repo.write(
        "build.rs",
        "fn main() {\n    panic!(\"broken build\");\n}\n",
    );
    repo.commit("chore: a build script that fails");

    let out = sj(&repo, &["verify"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    // `build-failed . <error>`: no file location, cargo's first `error` line, single spaces.
    assert!(
        stdout
            .lines()
            .map(str::trim)
            .any(|l| l.starts_with("build-failed . error") && !l.contains("  ")),
        "{stdout}"
    );
    assert!(!stdout.contains("verify: ok"), "{stdout}");
}
