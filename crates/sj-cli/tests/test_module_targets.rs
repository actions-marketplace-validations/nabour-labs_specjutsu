//! `sj test <ID>` for tests in a module of a test target
//! (specjutsu/changes/module-test-targets).

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::{spec_md, Repo};

const APP_TOML: &str =
    "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";
const BROKEN: &str = "#[test]\nfn b_broken() { nope(); }\n";

#[test]
fn run_058_a_test_in_a_module_of_a_test_target_runs_with_that_target() {
    let repo = Repo::with_lib("");
    repo.write("Cargo.toml", APP_TOML);
    repo.write(
        "openspec/specs/math/spec.md",
        &spec_md(&[("FOO-001", "Add")]),
    );
    repo.write("tests/it/main.rs", "mod math;\n");
    repo.write("tests/it/math.rs", "#[test]\nfn foo_001_adds() {}\n");
    repo.write("tests/b.rs", BROKEN);

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["test", "FOO-001", "--json", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("stdout is not one JSON object ({e}): {out:?}"));
    assert_eq!(v["build_failed"], false, "{v}");
    assert_eq!(v["pass"], true, "{v}");
    assert_eq!(out.status.code(), Some(0), "{v}");
    let tests = v["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1, "{v}");
    // libtest names a test in a module by its path: `math::foo_001_adds`.
    let path = tests[0]["path"].as_str().unwrap();
    assert_eq!(path.rsplit("::").next(), Some("foo_001_adds"), "{v}");
    assert_eq!(tests[0]["result"], "passed", "{v}");
    assert_eq!(tests[0]["ids"], serde_json::json!(["FOO-001"]), "{v}");
}
