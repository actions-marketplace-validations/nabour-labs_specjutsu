//! GATE-124..131 (specjutsu/changes/test-drift): the gate runs the last `test(<ID>)` commit's
//! tests and support files on head's code, so a test weakened after its red commit fails.

#[path = "../../sj-core/tests/support/mod.rs"]
mod support;

use assert_cmd::Command;
use support::Repo;

const STUB: &str = "pub fn slugify(s: &str) -> String {\n    s.to_string()\n}\n";
const LAZY: &str =
    "pub fn slugify(s: &str) -> String {\n    s.to_lowercase().replace(' ', \"-\")\n}\n";
const CORRECT: &str = "pub fn slugify(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(\"-\")
}
";

const NAME: &str = "txt_002_slugifies_a_greeting";
const TEST: &str = "#[test]
fn txt_002_slugifies_a_greeting() {
    assert_eq!(demo::slugify(\"  Hello,  World! \"), \"hello-world\");
}
";

fn weakened() -> String {
    TEST.replace("\"  Hello,  World! \"", "\"Hello World\"")
}

/// A repo whose base has `src/lib.rs` = `base_lib`, on a branch `slug` whose first commit,
/// with the subject `subject`, adds TXT-002 and `files`.
fn branch_with(base_lib: &str, subject: &str, files: &[(&str, &str)]) -> Repo {
    let repo = Repo::with_lib(base_lib);
    repo.branch("slug");
    repo.add_change("slug", &[("TXT-002", "Slugifies a title")]);
    commit(&repo, subject, files);
    repo
}

fn red(files: &[(&str, &str)]) -> Repo {
    branch_with(STUB, "test(TXT-002): red", files)
}

fn commit(repo: &Repo, subject: &str, files: &[(&str, &str)]) {
    for (path, content) in files {
        repo.write(path, content);
    }
    repo.commit(subject);
}

fn gate(repo: &Repo) -> (Option<i32>, String) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .arg("gate")
        .arg("--root")
        .arg(repo.path())
        .args(["--base", "main"])
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

fn assert_weakened(code: Option<i32>, out: &str) {
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("fail    test-weakened TXT-002"), "{out}");
}

fn assert_passes(code: Option<i32>, out: &str) {
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("gate: pass"), "{out}");
}

#[test]
fn gate_124_test_weakened_in_the_green_commit_fails() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    let red_commit = repo.git(&["rev-parse", "HEAD"]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &weakened()), ("src/lib.rs", LAZY)],
    );
    let (code, out) = gate(&repo);
    assert_weakened(code, &out);
    let finding = out
        .lines()
        .find(|l| l.starts_with("fail    test-weakened TXT-002"))
        .unwrap();
    assert!(finding.contains(NAME), "{out}");
    assert!(
        out.lines()
            .any(|l| l.trim_start().starts_with("fix:") && l.contains(&red_commit[..7])),
        "no fix: line naming {}\n{out}",
        &red_commit[..7]
    );
}

#[test]
fn gate_125_test_weakened_in_any_other_commit_fails() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", LAZY)]);
    commit(&repo, "chore: tidy", &[("tests/slug.rs", &weakened())]);
    let (code, out) = gate(&repo);
    assert_weakened(code, &out);
}

#[test]
fn gate_126_renamed_or_reformatted_test_passes() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    let renamed = "#[test]
fn txt_002_turns_a_greeting_into_a_slug() {
    let slug = demo::slugify(
        \"  Hello,  World! \",
    );
    assert_eq!(slug, \"hello-world\");
}
";
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", renamed), ("src/lib.rs", CORRECT)],
    );
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
    assert!(!out.contains("test-weakened"), "{out}");
    assert!(!out.contains("test-changed"), "{out}");
}

#[test]
fn gate_127_strengthened_test_passes() {
    let repo = red(&[("tests/slug.rs", TEST)]);
    let stronger = TEST.replace(
        "\n}\n",
        "\n    assert_eq!(demo::slugify(\"Rust: the Book\"), \"rust-the-book\");\n}\n",
    );
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &stronger), ("src/lib.rs", CORRECT)],
    );
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
}

#[test]
fn gate_129_helper_weakened_after_red_fails() {
    let helper = "pub fn assert_slug(actual: &str, expected: &str) {
    assert_eq!(actual, expected);
}
";
    let holds = "pub fn assert_slug(actual: &str, expected: &str) {
    let _ = (actual, expected);
}
";
    let test = "mod support;

#[test]
fn txt_002_slugifies_a_greeting() {
    let slug = demo::slugify(\"  Hello,  World! \");
    assert!(!slug.is_empty());
    support::assert_slug(&slug, \"hello-world\");
}
";
    // Base has no `slugify`: the emptied helper is overlaid there, and only a compile error
    // keeps the test red on base, so nothing but the drift check can catch it.
    let repo = branch_with(
        "",
        "test(TXT-002): red",
        &[("tests/slug.rs", test), ("tests/support/mod.rs", helper)],
    );
    commit(&repo, "feat(TXT-002): add slugify", &[("src/lib.rs", LAZY)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/support/mod.rs", holds)],
    );
    assert_eq!(
        repo.git(&["show", "--name-only", "--format=", "HEAD"])
            .trim(),
        "tests/support/mod.rs"
    );
    let (code, out) = gate(&repo);
    assert_weakened(code, &out);
    assert!(!out.contains("not-overlaid"), "{out}");
    assert!(!out.contains("green-on-base"), "{out}");
}

#[test]
fn gate_130_unchanged_test_is_not_run_again() {
    // Every execution of the test, in any checkout, appends a line to a file outside the repo.
    let outside = tempfile::tempdir().unwrap();
    let log = outside.path().join("runs.log");
    let test = format!(
        "#[test]
fn txt_002_slugifies_a_greeting() {{
    use std::io::Write;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open({:?})
        .unwrap();
    writeln!(log, \"{{}}\", std::env::current_dir().unwrap().display()).unwrap();
    assert_eq!(demo::slugify(\"  Hello,  World! \"), \"hello-world\");
}}
",
        log.display().to_string()
    );
    let repo = red(&[("tests/slug.rs", &test)]);
    commit(&repo, "feat(TXT-002): green", &[("src/lib.rs", CORRECT)]);
    assert!(!log.exists());
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
    let runs = std::fs::read_to_string(&log).unwrap();
    // One run at head and one for red-on-base.
    assert_eq!(runs.lines().count(), 2, "test ran in:\n{runs}\n{out}");
}

#[test]
fn gate_131_branch_without_test_commits_is_gated_as_before() {
    // The test is weakened along the way, but no commit has a `test(…)` subject.
    let repo = branch_with(STUB, "add a slug test", &[("tests/slug.rs", TEST)]);
    commit(
        &repo,
        "feat(TXT-002): green",
        &[("tests/slug.rs", &weakened()), ("src/lib.rs", LAZY)],
    );
    let (code, out) = gate(&repo);
    assert_passes(code, &out);
}
