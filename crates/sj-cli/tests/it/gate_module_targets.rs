//! `sj gate` for tests in a module of a test target
//! (specjutsu/changes/module-test-targets).

use crate::approved;
use crate::support;

use assert_cmd::Command;
use support::Repo;

const ADD_BUG: &str = "pub fn add(a: i32, b: i32) -> i32 { a - b }\n";
const ADD_OK: &str = "pub fn add(a: i32, b: i32) -> i32 { a + b }\n";
const AUTH_TEST: &str = "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(2, 2), 4); }\n";

/// Exit code and stdout of `sj gate --base main` in `repo`.
fn gate(repo: &Repo) -> (Option<i32>, String) {
    run_gate(Command::cargo_bin("sj").unwrap(), repo)
}

fn run_gate(mut sj: Command, repo: &Repo) -> (Option<i32>, String) {
    let out = sj
        .arg("gate")
        .arg("--root")
        .arg(repo.path())
        .args(["--base", "main"])
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A branch that adds AUTH-004 with its test in `tests/it/auth.rs` and sets the lib to
/// [`ADD_OK`], over a `main` whose lib is `base_lib`. The change is approved.
fn auth_004(base_lib: &str) -> Repo {
    let repo = Repo::with_lib(base_lib);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod auth;\n");
    repo.write("tests/it/auth.rs", AUTH_TEST);
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    repo
}

#[test]
fn gate_124_a_module_test_that_fails_its_assertion_on_base_is_red_assert() {
    let repo = auth_004(ADD_BUG);
    assert_eq!(
        gate(&repo),
        (
            Some(0),
            "gate: pass — 1 scenario proven (1 red:assert)\n".to_string()
        )
    );
}

#[test]
fn gate_125_a_module_test_that_passes_on_base_fails_the_gate() {
    let repo = auth_004(ADD_OK);
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("fail    green-on-base AUTH-004 auth_004_adds"),
        "{out}"
    );
}

#[test]
fn gate_126_same_named_tests_in_two_modules_are_judged_separately() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add"), ("AUTH-005", "Zero")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "// spec: AUTH-004\n#[test]\nfn works() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    // 0 + 0 is 0 with the bug too, so this one passes on base.
    repo.write(
        "tests/it/b.rs",
        "// spec: AUTH-005\n#[test]\nfn works() { assert_eq!(demo::add(0, 0), 0); }\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("fail    green-on-base AUTH-005 works"),
        "{out}"
    );
    assert!(!out.contains("green-on-base AUTH-004"), "{out}");
}

#[test]
fn gate_127_only_the_tests_under_check_run_on_base() {
    // Outside the repo, so the head checkout and the base checkout append to the same file.
    let outside = tempfile::tempdir().unwrap();
    let marker = outside.path().join("runs");
    let repo = Repo::with_lib(ADD_BUG);
    repo.write("tests/it/main.rs", "mod other;\n");
    repo.write(
        "tests/it/other.rs",
        &format!(
            "#[test]\nfn unchanged() {{\n    use std::io::Write;\n    \
             let mut f = std::fs::OpenOptions::new()\n        \
             .create(true).append(true).open({marker:?}).unwrap();\n    \
             f.write_all(b\"ran\\n\").unwrap();\n}}\n"
        ),
    );
    repo.commit("an unchanged test");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod auth;\nmod other;\n");
    repo.write("tests/it/auth.rs", AUTH_TEST);
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    let (code, out) = gate(&repo);
    let runs = std::fs::read_to_string(&marker).unwrap_or_default();
    assert_eq!(
        (code, out.as_str(), runs.as_str()),
        (
            Some(0),
            "gate: pass — 1 scenario proven (1 red:assert)\n",
            "ran\n"
        )
    );
}

#[test]
fn gate_126_a_test_of_another_module_does_not_stand_in_for_one_that_did_not_run() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    // The feature exists only at head, so the linked `works` is compiled out on base.
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &format!("{manifest}\n[features]\ndefault = [\"new\"]\nnew = []\n"),
    );
    repo.write(
        "tests/it/main.rs",
        "mod b;\n\n// spec: AUTH-004\n#[cfg(feature = \"new\")]\n#[test]\nfn works() { assert!(true); }\n",
    );
    // Unlinked, and fails on base: its result must not be taken for `works` of main.rs.
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn works() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, out) = gate(&repo);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("not-run-on-base AUTH-004 works"), "{out}");
}

/// Exit code and stdout of the gate, with `CARGO_TERM_COLOR` set to `color`, over a branch
/// whose AUTH-004 test is in a file that is no test target of its own.
fn gate_with_a_missing_target(color: &str) -> (Option<i32>, String) {
    let repo = Repo::with_lib(ADD_OK);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"it\"\npath = \"tests/it.rs\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it.rs", "");
    repo.commit("a declared test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    // Cargo builds this file only as `mod math` of target `it`: there is no target `math`.
    repo.write("tests/it.rs", "mod math;\n");
    repo.write("tests/math.rs", AUTH_TEST);
    repo.commit("test(AUTH-004): adds");
    let mut sj = Command::cargo_bin("sj").unwrap();
    sj.env("CARGO_TERM_COLOR", color);
    run_gate(sj, &repo)
}

#[test]
fn gate_128_a_test_whose_target_does_not_exist_is_unverifiable() {
    let (code, out) = gate_with_a_missing_target("never");
    let failures: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("fail"))
        .map(str::trim_start)
        .collect();
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["unverifiable AUTH-004 auth_004_adds (no test target `math` on base)"]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_128_a_missing_target_is_unverifiable_when_cargo_colours_its_output() {
    let (code, out) = gate_with_a_missing_target("always");
    let failures: Vec<&str> = out
        .lines()
        .filter_map(|l| l.strip_prefix("fail"))
        .map(str::trim_start)
        .collect();
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["unverifiable AUTH-004 auth_004_adds (no test target `math` on base)"]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

/// [`ADD_OK`] plus a `sub` that a base lib of [`ADD_OK`] does not have.
const ADD_AND_SUB: &str =
    "pub fn add(a: i32, b: i32) -> i32 { a + b }\npub fn sub(a: i32, b: i32) -> i32 { a - b }\n";

/// Exit code, failure lines and whole stdout of the gate, with `CARGO_TERM_COLOR` set to
/// `color`.
fn gate_failures(repo: &Repo, color: &str) -> (Option<i32>, Vec<String>, String) {
    let mut sj = Command::cargo_bin("sj").unwrap();
    sj.env("CARGO_TERM_COLOR", color);
    let (code, out) = run_gate(sj, repo);
    let failures = out
        .lines()
        .filter_map(|l| l.strip_prefix("fail"))
        .map(|l| l.trim_start().to_string())
        .collect();
    (code, failures, out)
}

/// The gate over a branch that adds AUTH-004 in `tests/it/a.rs`, whose test calls a `sub`
/// that base lacks, and AUTH-005 in `tests/it/b.rs`, whose test passes on base.
fn gate_with_a_sibling_compile_error(color: &str) -> (Option<i32>, Vec<String>, String) {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Sub"), ("AUTH-005", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_subtracts() { assert_eq!(demo::sub(4, 2), 2); }\n",
    );
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn auth_005_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    gate_failures(&repo, color)
}

#[test]
fn gate_129_a_passing_test_is_not_proven_by_a_sibling_modules_compile_error() {
    let (code, failures, out) = gate_with_a_sibling_compile_error("never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-005 auth_005_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_129_a_sibling_modules_compile_error_is_isolated_when_cargo_colours_its_output() {
    let (code, failures, out) = gate_with_a_sibling_compile_error("always");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-005 auth_005_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_130_a_shared_helper_that_does_not_compile_on_base_proves_nothing() {
    let repo = Repo::with_lib(ADD_OK);
    repo.write("tests/it/main.rs", "");
    repo.commit("an empty module test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write(
        "tests/it/main.rs",
        "mod a;\n\npub fn helper() -> i32 { demo::sub(4, 2) }\n",
    );
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-004 auth_004_adds (tests/it/main.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_129_a_module_that_only_fails_once_a_sibling_is_emptied_is_unverifiable() {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Sub"), ("AUTH-005", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "pub fn two() -> i32 { demo::add(1, 1) }\n\n\
         #[test]\nfn auth_004_subtracts() { assert_eq!(demo::sub(4, two()), 2); }\n",
    );
    // No error of its own on base: it stops compiling only when `a` is emptied.
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn auth_005_adds() { assert_eq!(demo::add(crate::a::two(), 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-005 auth_005_adds (tests/it/a.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
}

#[test]
fn gate_130_a_helper_module_that_does_not_compile_on_base_proves_nothing() {
    let repo = Repo::with_lib(ADD_OK);
    repo.write("tests/it/main.rs", "");
    repo.commit("an empty module test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod common;\nmod a;\n");
    repo.write(
        "tests/it/common.rs",
        "pub fn two() -> i32 { demo::add(1, 1) }\npub fn helper() -> i32 { demo::sub(4, 2) }\n",
    );
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(crate::common::two(), 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-004 auth_004_adds (tests/it/common.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_129_a_test_in_a_child_of_a_module_that_does_not_compile_on_base_is_unverifiable() {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_AND_SUB);
    repo.write("tests/it/main.rs", "mod a;\n");
    repo.write(
        "tests/it/a.rs",
        "mod inner;\n\npub fn helper() -> i32 { demo::sub(4, 2) }\n",
    );
    repo.write(
        "tests/it/a/inner.rs",
        "#[test]\nfn auth_004_adds() { assert_eq!(demo::add(2, 2), 4); }\n",
    );
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec![
                "unverifiable AUTH-004 auth_004_adds (tests/it/a.rs does not compile on base)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_131_a_sibling_test_that_crashes_the_binary_on_base_proves_nothing() {
    let repo = Repo::with_lib(ADD_BUG);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add"), ("AUTH-005", "Zero")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod a;\nmod b;\n");
    repo.write(
        "tests/it/a.rs",
        "#[test]\nfn auth_004_adds() {\n    \
         if demo::add(2, 2) != 4 {\n        std::process::abort();\n    }\n    assert_eq!(demo::add(2, 2), 4);\n}\n",
    );
    // Passes on base, but the abort in `a` ends the binary long before it can report.
    repo.write(
        "tests/it/b.rs",
        "#[test]\nfn auth_005_adds_zero() {\n    \
         std::thread::sleep(std::time::Duration::from_secs(3));\n    \
         assert_eq!(demo::add(0, 0), 0);\n}\n",
    );
    repo.commit("feat(AUTH-004, AUTH-005): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    let auth_005: Vec<&String> = failures.iter().filter(|l| l.contains("AUTH-005")).collect();
    assert_eq!(
        (code, auth_005),
        (
            Some(1),
            vec![
                &"unverifiable AUTH-005 auth_005_adds_zero (test target `it` ended on base before reporting a result)"
                    .to_string()
            ]
        ),
        "{out}"
    );
    assert!(
        !out.lines()
            .any(|l| l.contains("AUTH-005") && l.contains("red:compile")),
        "{out}"
    );
    assert!(!out.contains("proven ("), "{out}");
}

#[test]
fn gate_132_a_module_in_a_folder_named_tests_belongs_to_its_target() {
    let repo = Repo::with_lib(ADD_OK);
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("tests/it/main.rs", "mod tests {\n    mod math;\n}\n");
    repo.write("tests/it/tests/math.rs", AUTH_TEST);
    repo.commit("test(AUTH-004): adds");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-004 auth_004_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_133_a_declared_name_for_a_module_target_is_the_one_run_on_base() {
    let repo = Repo::with_lib(ADD_BUG);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"integration\"\npath = \"tests/it/main.rs\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it/main.rs", "");
    repo.commit("a declared module test target");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("src/lib.rs", ADD_OK);
    repo.write("tests/it/main.rs", "mod auth;\n");
    repo.write("tests/it/auth.rs", AUTH_TEST);
    approved::approve(repo.path(), "auth");
    repo.commit("feat(AUTH-004): green");
    let (code, _, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "gate: pass — 1 scenario proven (1 red:assert)\n")
    );
}

#[test]
fn gate_132_a_module_in_a_folder_named_tests_belongs_to_a_target_declared_without_a_path() {
    let repo = Repo::with_lib(ADD_OK);
    let manifest = std::fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    repo.write(
        "Cargo.toml",
        &manifest.replace(
            "\n[workspace]\n",
            "autotests = false\n\n[[test]]\nname = \"it\"\n\n[workspace]\n",
        ),
    );
    repo.write("tests/it/main.rs", "");
    repo.commit("a test target declared without a path");
    repo.branch("feature");
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    repo.write("tests/it/main.rs", "mod tests {\n    mod math;\n}\n");
    repo.write("tests/it/tests/math.rs", AUTH_TEST);
    repo.commit("test(AUTH-004): adds");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(
        (code, failures),
        (
            Some(1),
            vec!["green-on-base AUTH-004 auth_004_adds".to_string()]
        ),
        "{out}"
    );
}

#[test]
fn gate_131_a_module_test_in_a_crate_moved_by_the_change_is_not_a_compile_failure() {
    let repo = Repo::with_lib(ADD_OK);
    std::fs::remove_dir_all(repo.path().join("src")).unwrap();
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n",
    );
    repo.write(
        "crates/a/Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.0.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/a/src/lib.rs", ADD_OK);
    repo.commit("a workspace with member crates/a");
    repo.branch("feature");
    repo.git(&["mv", "crates/a", "crates/b"]);
    repo.add_change("auth", &[("AUTH-004", "Add")]);
    // Nothing runs on base, where there is no crates/b, and the test passes on the old code.
    repo.write("crates/b/tests/it/main.rs", "mod auth;\n");
    repo.write("crates/b/tests/it/auth.rs", AUTH_TEST);
    repo.commit("feat(AUTH-004): green");
    let (code, failures, out) = gate_failures(&repo, "never");
    assert_eq!(code, Some(1), "{out}");
    assert!(
        failures.contains(&"not-run-on-base AUTH-004 auth_004_adds".to_string()),
        "{out}"
    );
    assert!(!out.contains("proven"), "{out}");
}
