//! The `[apply] pairing` setting (specjutsu/changes/pairing).

use std::path::Path;

use assert_cmd::Command;

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("HOME", root.join("home"))
        .args(args);
    c
}

/// Run `sj next` with `[apply]` holding `line`; it must exit 2. Returns stderr.
fn refused(root: &Path, line: &str) -> String {
    std::fs::write(
        root.join("specjutsu.toml"),
        format!("schema = 1\nmode = \"guided\"\n\n[apply]\n{line}\n"),
    )
    .unwrap();
    let out = sj(root, &["next", "demo"])
        .assert()
        .code(2)
        .get_output()
        .stderr
        .clone();
    String::from_utf8(out).unwrap()
}

// spec: CONF-074
#[test]
fn conf_074_a_bad_pairing_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("specjutsu.toml"),
        "schema = 1\nmode = \"guided\"\n",
    )
    .unwrap();
    sj(root, &["spec", "new", "demo"]).assert().success();
    std::fs::write(
        root.join("specjutsu/changes/demo/tasks.md"),
        "# Tasks\n\n## 1. Docs\n- [ ] 1.1 Write the readme (no-scenario: docs)\n",
    )
    .unwrap();

    let err = refused(root, "pairing = \"both\"");
    for value in ["both", "split", "single", "auto"] {
        assert!(err.contains(value), "no `{value}` in:\n{err}");
    }

    let err = refused(root, "pairng = \"single\"");
    assert!(err.contains("unknown key `pairng`"), "{err}");
}
