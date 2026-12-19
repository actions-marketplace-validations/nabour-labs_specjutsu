//! `sj ids reserve` (specjutsu/changes/ids-reserve): numbers held for a change in the main
//! worktree's self-ignoring `.specjutsu/ids.json`.

use std::path::{Path, PathBuf};
use std::process::Command as Std;

use assert_cmd::Command;

/// A spec whose scenarios use AUTH-001..AUTH-004.
const AUTH_SPEC: &str =
    "## Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n\
#### Scenario: AUTH-001 One\n- **WHEN** one\n- **THEN** one holds\n\n\
#### Scenario: AUTH-002 Two\n- **WHEN** two\n- **THEN** two holds\n\n\
#### Scenario: AUTH-003 Three\n- **WHEN** three\n- **THEN** three holds\n\n\
#### Scenario: AUTH-004 Four\n- **WHEN** four\n- **THEN** four holds\n";

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Std::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
        ])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// `<tmp>/app`: a git repository on `main` whose committed specs hold AUTH-001..AUTH-004,
/// with no `.specjutsu/` folder and nothing that ignores it.
fn repo(tmp: &Path) -> PathBuf {
    let main = tmp.join("app");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    put(&main, "specjutsu.toml", "schema = 1\nmode = \"guided\"\n");
    put(&main, "openspec/specs/auth/spec.md", AUTH_SPEC);
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);
    main
}

fn reserve(dir: &Path, change: &str, prefix: &str, n: &str) -> std::process::Output {
    Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "reserve", change, prefix, n])
        .current_dir(dir)
        .output()
        .unwrap()
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn ids_json(dir: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(dir.join(".specjutsu/ids.json"))
        .expect(".specjutsu/ids.json exists");
    serde_json::from_str(&text).unwrap()
}

/// The (from, to) ranges `.specjutsu/ids.json` in `dir` holds for `change` and `prefix`.
fn held(dir: &Path, change: &str, prefix: &str) -> Vec<(u64, u64)> {
    let v = ids_json(dir);
    assert_eq!(v["v"], 1, "ids.json version: {v}");
    v["reservations"]
        .as_array()
        .expect("reservations is an array")
        .iter()
        .filter(|r| r["change"] == change && r["prefix"] == prefix)
        .map(|r| (r["from"].as_u64().unwrap(), r["to"].as_u64().unwrap()))
        .collect()
}

// spec: IDS-029
#[test]
fn ids_029_reserve_the_next_numbers() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let out = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout(&out), "reserved AUTH-005..007 for add-login\n");
    assert_eq!(held(&main, "add-login", "AUTH"), vec![(5, 7)]);
}

// spec: IDS-030
#[test]
fn ids_030_a_second_reservation_continues_after_the_first() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");

    let out = reserve(&main, "add-logout", "AUTH", "2");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout(&out), "reserved AUTH-008..009 for add-logout\n");
}

// spec: IDS-031
#[test]
fn ids_031_reservations_are_shared_by_every_worktree() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);

    let first = reserve(&main, "add-login", "AUTH", "3");
    assert_eq!(stdout(&first), "reserved AUTH-005..007 for add-login\n");

    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "../app-logout",
            "-b",
            "spec/add-logout",
        ],
    );
    let linked = tmp.join("app-logout");

    let out = reserve(&linked, "add-logout", "AUTH", "1");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout(&out), "reserved AUTH-008..008 for add-logout\n");
    assert_eq!(held(&main, "add-logout", "AUTH"), vec![(8, 8)]);
    let linked_json = linked.join(".specjutsu/ids.json");
    assert!(
        !linked_json.exists() || held(&linked, "add-logout", "AUTH").is_empty(),
        "the reservation went to the linked worktree's {}",
        linked_json.display()
    );
}

// spec: IDS-037
#[test]
fn ids_037_the_local_folder_ignores_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let tmp = tmp.path().canonicalize().unwrap();
    let main = repo(&tmp);
    assert!(!main.join(".specjutsu").exists());

    let out = reserve(&main, "add-login", "AUTH", "1");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let ignore = std::fs::read_to_string(main.join(".specjutsu/.gitignore"))
        .expect(".specjutsu/.gitignore exists");
    assert_eq!(ignore.trim_end(), "*");
    let status = git(&main, &["status", "--porcelain"]);
    let local: Vec<&str> = status
        .lines()
        .filter(|l| l.contains(".specjutsu"))
        .collect();
    assert!(local.is_empty(), "git status shows .specjutsu/: {local:?}");
}
