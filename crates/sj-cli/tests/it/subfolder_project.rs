//! GATE-120, GATE-121, GATE-122, GATE-123, AUDIT-080, LOOP-120, LOOP-121
//! (specjutsu/changes/fix-subfolder-path-base): a project whose `specjutsu.toml` folder is a
//! subfolder of its git repository is judged like one at the top of the repository.

use crate::approved;
use crate::support;

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use support::Repo;

const CARGO: &str =
    "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";
const ONE: &str = "pub fn one() -> i32 { 1 }\n";
const MATH_SPEC: &str = "## Requirements\n\n### Requirement: Math\nThe system SHALL do math.\n\n\
                         #### Scenario: MATH-001 One\n- **WHEN** called\n- **THEN** it works\n";
const TWO_SPEC: &str =
    "## ADDED Requirements\n\n### Requirement: Two\nThe system SHALL count to two.\n\n\
                        #### Scenario: MATH-002 Two\n- **WHEN** called\n- **THEN** it works\n";
const ONE_TEST: &str = "#[test]\nfn math_001_one() { assert_eq!(demo::one(), 1); }\n";

/// A repository on `main` whose project sits in `dir` (empty, or ending in `/`): a crate with
/// `one()`, MATH-001 in its specs and that scenario's test. The work tree is left on a new
/// `feature` branch. Returns the repository and the project root.
fn project(dir: &str) -> (Repo, PathBuf) {
    let repo = Repo::with_lib("");
    repo.write(".gitignore", "target/\nCargo.lock\n.specjutsu/\n");
    let w = |rel: &str, content: &str| repo.write(&format!("{dir}{rel}"), content);
    w("Cargo.toml", CARGO);
    w("src/lib.rs", ONE);
    w("openspec/specs/math/spec.md", MATH_SPEC);
    w("tests/one.rs", ONE_TEST);
    repo.commit("base");
    repo.branch("feature");
    let root = repo.path().join(dir);
    (repo, root)
}

/// Add MATH-002 in a change, with its test and `two()`, committed.
fn add_two(repo: &Repo, dir: &str) {
    let w = |rel: &str, content: &str| repo.write(&format!("{dir}{rel}"), content);
    w("openspec/changes/add-two/proposal.md", "## Why\n\nTest.\n");
    w("openspec/changes/add-two/specs/math/spec.md", TWO_SPEC);
    w(
        "openspec/changes/add-two/tasks.md",
        "- [ ] 1.1 Two (MATH-002)\n",
    );
    w(
        "tests/two.rs",
        "#[test]\nfn math_002_two() { assert_eq!(demo::two(), 2); }\n",
    );
    w("src/lib.rs", &format!("{ONE}pub fn two() -> i32 {{ 2 }}\n"));
    repo.commit("feat(MATH-002): green");
}

/// A source change no scenario covers: `src/extra.rs` committed, `src/scratch.rs` untracked.
fn unspecified_sources(repo: &Repo, dir: &str) {
    repo.write(&format!("{dir}src/extra.rs"), "pub fn e() {}\n");
    repo.commit("extra");
    repo.write(&format!("{dir}src/scratch.rs"), "pub fn s() {}\n");
}

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.args(args).arg("--root").arg(root);
    c
}

fn stdout(c: &mut Command) -> (Option<i32>, String) {
    let out = c.output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

/// `sj gate --base main` on a project in `dir` whose branch adds MATH-002, approved.
fn gate_with_two_added(dir: &str) -> (Option<i32>, String) {
    let (repo, root) = project(dir);
    add_two(&repo, dir);
    approved::approve(&root, "add-two");
    repo.commit("spec(add-two): approve");
    stdout(&mut sj(&root, &["gate", "--base", "main"]))
}

/// `sj gate --base main` on a project in `dir` whose branch only changes sources.
fn gate_with_unspecified_sources(dir: &str) -> (Option<i32>, String) {
    let (repo, root) = project(dir);
    unspecified_sources(&repo, dir);
    stdout(&mut sj(&root, &["gate", "--base", "main"]))
}

const PASS: &str = "gate: pass — 1 scenario proven (1 red:compile)\n";
const UNSPECIFIED: &str = "unspecified change: src/extra.rs, src/scratch.rs\n";

#[test]
fn gate_120_the_gate_reads_the_base_spec_files_in_a_subfolder_project() {
    assert_eq!(gate_with_two_added("pkg/"), (Some(0), PASS.to_string()));
}

#[test]
fn gate_121_an_unspecified_source_change_is_named_relative_to_the_project_root() {
    let (code, out) = gate_with_unspecified_sources("pkg/");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(UNSPECIFIED), "{out}");
}

#[test]
fn gate_122_files_outside_the_project_folder_are_not_the_projects_changes() {
    let (repo, root) = project("pkg/");
    repo.write("other/src/lib.rs", "pub fn o() {}\n");
    repo.commit("other project");
    let (code, out) = stdout(&mut sj(&root, &["gate", "--base", "main"]));
    assert_eq!(code, Some(0), "{out}");
    assert!(!out.contains("other/"), "{out}");
}

#[test]
fn gate_123_keep_a_project_at_the_top_of_its_repository_is_gated_as_before() {
    assert_eq!(gate_with_two_added(""), (Some(0), PASS.to_string()));
    let (code, out) = gate_with_unspecified_sources("");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains(UNSPECIFIED), "{out}");
}

#[test]
fn audit_080_a_weakened_test_is_found_in_a_subfolder_project() {
    let (repo, root) = project("pkg/");
    repo.write(
        "pkg/tests/one.rs",
        "#[test]\nfn math_001_one() { let _ = demo::one(); }\n",
    );
    let (code, out) = stdout(&mut sj(&root, &["audit", "--base", "main"]));
    assert_eq!(code, Some(1), "{out}");
    assert!(
        out.contains("weakened-test tests/one.rs › math_001_one (1 → 0 assertions)"),
        "{out}"
    );
}

#[test]
fn loop_120_sj_next_lists_changed_files_relative_to_the_project_root() {
    let (repo, root) = project("pkg/");
    add_two(&repo, "pkg/");
    repo.write("other/notes.md", "beside\n");
    repo.commit("other");
    repo.write("pkg/src/scratch.rs", "pub fn s() {}\n");
    let (code, out) = stdout(&mut sj(&root, &["next", "--base", "main"]));
    assert_eq!(code, Some(0), "{out}");
    let files: Vec<&str> = out
        .lines()
        .skip_while(|l| *l != "files")
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .map(str::trim)
        .collect();
    assert!(
        files.contains(&"src/lib.rs")
            && files.contains(&"src/scratch.rs")
            && files.contains(&"tests/two.rs"),
        "{out}"
    );
    assert!(
        files
            .iter()
            .all(|f| !f.starts_with("pkg/") && !f.starts_with("other/")),
        "{out}"
    );
}

#[test]
fn loop_121_sj_verify_passes_a_subfolder_project_whose_base_has_specs() {
    let (repo, root) = project("pkg/");
    let w = |rel: &str, content: &str| repo.write(&format!("pkg/{rel}"), content);
    w("openspec/changes/add-two/proposal.md", "## Why\n\nTest.\n");
    w("openspec/changes/add-two/specs/math/spec.md", TWO_SPEC);
    w(
        "openspec/changes/add-two/tasks.md",
        "- [ ] 1.1 Two (MATH-002)\n",
    );
    w(
        "tests/two.rs",
        "#[test]\nfn math_002_two() { panic!(\"red\"); }\n",
    );
    repo.commit("test(MATH-002): red");
    sj(&root, &["test"]).assert().code(1);
    w(
        "tests/two.rs",
        "#[test]\nfn math_002_two() { assert_eq!(demo::two(), 2); }\n",
    );
    w("src/lib.rs", &format!("{ONE}pub fn two() -> i32 {{ 2 }}\n"));
    repo.commit("feat(MATH-002): green");
    sj(&root, &["test"]).assert().success();
    let (code, out) = stdout(&mut sj(&root, &["verify", "--base", "main"]));
    assert!(out.ends_with("verify: ok\n"), "{code:?} {out}");
}

#[test]
fn gate_185_merged_file_in_a_subfolder_project_takes_that_folders_attributes() {
    let crlf = |lines: &[&str]| lines.iter().map(|l| format!("{l}\r\n")).collect::<String>();
    let dir = "pkg/";
    let (repo, root) = project(dir);
    let w = |rel: &str, content: &str| repo.write(&format!("{dir}{rel}"), content);
    repo.git(&["checkout", "-q", "main"]);
    w(".gitattributes", "*.txt eol=crlf\n");
    w("tests/fixtures/expected.txt", &crlf(&["a", "z"]));
    w(
        "tests/fixtures/input.txt",
        &crlf(&["a", "1", "2", "3", "z"]),
    );
    repo.commit("add the fixtures");
    repo.git(&["checkout", "-q", "feature"]);
    repo.git(&["merge", "-q", "--ff-only", "main"]);
    w("openspec/changes/add-two/proposal.md", "## Why\n\nTest.\n");
    w("openspec/changes/add-two/specs/math/spec.md", TWO_SPEC);
    w(
        "tests/two.rs",
        "#[test]
fn math_002_two() {
    let first = |p: &str| std::fs::read_to_string(p).unwrap().split('\\n').next().unwrap().to_string();
    assert_eq!(first(\"tests/fixtures/input.txt\"), first(\"tests/fixtures/expected.txt\"));
    assert_eq!(demo::two(), 2);
}
",
    );
    w(
        "tests/fixtures/input.txt",
        &crlf(&["a", "one", "2", "3", "z"]),
    );
    repo.commit("test(MATH-002): red");
    w("src/lib.rs", &format!("{ONE}pub fn two() -> i32 {{ 2 }}\n"));
    repo.commit("feat(MATH-002): green");
    repo.git(&["checkout", "-q", "main"]);
    w(
        "tests/fixtures/input.txt",
        &crlf(&["a", "1", "2", "three", "z"]),
    );
    repo.commit("feat: spell out three");
    repo.git(&["checkout", "-q", "feature"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "merge main", "main"]);
    w(
        "tests/fixtures/input.txt",
        &crlf(&["a", "one", "two", "three", "z"]),
    );
    repo.commit("chore: spell out two");
    let (code, out) = stdout(sj(&root, &["gate", "--base", "main"]).current_dir(&root));
    assert!(!out.contains("test-weakened"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("gate: pass"), "{out}");
}
