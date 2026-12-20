//! IDS-029 to IDS-045 (specjutsu/changes/ids-rebase): `sj ids rebase --base <ref>` renumbers
//! the IDs an open change took that the base branch also took.

use crate::gate_id_clash::{failures, forked, gate_json, math_spec, on_main, MAIN_SPEC};
use crate::support::{self, Repo};

use assert_cmd::Command;

const MULT_SPEC: &str = "openspec/changes/mult/specs/math/spec.md";

fn read(repo: &Repo, rel: &str) -> String {
    std::fs::read_to_string(repo.path().join(rel)).unwrap()
}

/// `sj ids rebase --base main` on `repo`: (exit code, stdout).
fn rebase(repo: &Repo) -> (i32, String) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "rebase", "--base", "main", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            if out.stderr.is_empty() {
                String::new()
            } else {
                format!("\n[stderr]\n{}", String::from_utf8_lossy(&out.stderr))
            }
        ),
    )
}

fn stdout_lines(out: &str) -> Vec<&str> {
    out.split("\n[stderr]\n").next().unwrap().lines().collect()
}

#[test]
fn ids_029_an_id_the_base_branch_took_after_the_fork_is_renumbered() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    assert!(
        stdout_lines(&out).contains(&"renumbered MATH-002 to MATH-003 (Multiplies)"),
        "{out}"
    );
    let mult = read(&repo, MULT_SPEC);
    assert!(
        mult.lines()
            .any(|l| l == "#### Scenario: MATH-003 Multiplies"),
        "{mult}"
    );
    assert!(!mult.contains("MATH-002"), "{mult}");

    let v = gate_json(&repo);
    assert!(
        !failures(&v).iter().any(|f| f.starts_with("id-taken")),
        "{v}"
    );
}

#[test]
fn ids_032_a_duplicate_after_merging_the_base_renumbers_the_changes_copy() {
    let repo = forked();
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");
    let main_content = math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]);
    on_main(&repo, |r| r.write(MAIN_SPEC, &main_content));
    repo.git(&["merge", "-q", "--no-edit", "main"]);

    let (_code, out) = rebase(&repo);
    let mult = read(&repo, MULT_SPEC);
    assert!(
        mult.lines()
            .any(|l| l == "#### Scenario: MATH-003 Multiplies"),
        "{out}\n{mult}"
    );
    assert!(!mult.contains("MATH-002"), "{out}\n{mult}");
    assert_eq!(read(&repo, MAIN_SPEC), main_content, "{out}");
}

#[test]
fn ids_033_several_clashes_get_distinct_numbers() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[
                ("MATH-001", "Adds"),
                ("MATH-002", "Subtracts"),
                ("MATH-003", "Negates"),
            ]),
        )
    });
    repo.add_change(
        "mult",
        &[("MATH-002", "Multiplies"), ("MATH-003", "Divides")],
    );
    repo.commit("spec: propose mult");

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    let lines = stdout_lines(&out);
    let first = lines
        .iter()
        .position(|l| *l == "renumbered MATH-002 to MATH-004 (Multiplies)");
    let second = lines
        .iter()
        .position(|l| *l == "renumbered MATH-003 to MATH-005 (Divides)");
    assert!(
        matches!((first, second), (Some(a), Some(b)) if a < b),
        "expected MATH-002 -> MATH-004 then MATH-003 -> MATH-005:\n{out}"
    );
}

#[test]
fn ids_034_the_same_scenario_on_both_sides_is_left_alone() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    // The same name and steps (`- **WHEN** called` / `- **THEN** it works`) as main's copy.
    repo.add_change("sub", &[("MATH-002", "Subtracts")]);
    repo.commit("spec: propose sub");
    let sub_rel = "openspec/changes/sub/specs/math/spec.md";
    let main_before = read(&repo, MAIN_SPEC);
    let sub_before = read(&repo, sub_rel);
    assert_eq!(sub_before, support::spec_md(&[("MATH-002", "Subtracts")]));

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    assert!(stdout_lines(&out).contains(&"0 clashes"), "{out}");
    assert_eq!(read(&repo, MAIN_SPEC), main_before);
    assert_eq!(read(&repo, sub_rel), sub_before);
    assert_eq!(repo.git(&["status", "--porcelain"]).trim(), "", "{out}");
}

/// The `(first, second)` files of `sj gate --base main`'s `duplicate-id <id>` failure.
fn duplicate_files(repo: &Repo, id: &str) -> (String, String) {
    let v = gate_json(repo);
    let prefix = format!("duplicate-id {id} (");
    let line = failures(&v)
        .into_iter()
        .find(|f| f.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no {prefix:?} failure in {v}"));
    let inner = line[prefix.len()..].trim_end_matches(')');
    let (a, b) = inner
        .split_once(" and ")
        .unwrap_or_else(|| panic!("unparsed {line:?}"));
    let file = |s: &str| s.rsplit_once(':').unwrap().0.to_string();
    (file(a), file(b))
}

#[test]
fn ids_038_a_duplicate_inside_the_branch_renumbers_only_the_second_copy() {
    let repo = forked();
    repo.add_change("add", &[("MATH-005", "Adds three numbers")]);
    repo.add_change("mult", &[("MATH-005", "Multiplies")]);
    repo.commit("spec: propose add and mult");
    let (first, second) = duplicate_files(&repo, "MATH-005");
    assert_ne!(first, second);

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    let first_after = read(&repo, &first);
    let second_after = read(&repo, &second);
    assert!(
        first_after.contains("#### Scenario: MATH-005 ") && !first_after.contains("MATH-006"),
        "first copy {first} must keep MATH-005:\n{out}\n{first_after}"
    );
    assert!(
        second_after.contains("#### Scenario: MATH-006 ") && !second_after.contains("MATH-005"),
        "second copy {second} must be renumbered to MATH-006:\n{out}\n{second_after}"
    );
}

#[test]
fn ids_039_a_modified_copy_is_never_renumbered() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    let sub_rel = "openspec/changes/sub/specs/math/spec.md";
    repo.write("openspec/changes/sub/proposal.md", "## Why\n\nTest.\n");
    repo.write(
        sub_rel,
        "## MODIFIED Requirements\n\n### Requirement: Math\nThe system SHALL do math.\n\n\
         #### Scenario: MATH-002 Subtracts\n- **WHEN** called with 5 and 3\n\
         - **THEN** it returns 2\n\n",
    );
    repo.commit("spec: propose sub");

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    assert!(stdout_lines(&out).contains(&"0 clashes"), "{out}");
    let sub = read(&repo, sub_rel);
    assert!(
        sub.lines()
            .any(|l| l == "#### Scenario: MATH-002 Subtracts"),
        "{out}\n{sub}"
    );
}

#[test]
fn ids_043_a_new_scenario_under_a_modified_requirement_is_renumbered() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    repo.write("openspec/changes/mult/proposal.md", "## Why\n\nTest.\n");
    repo.write(
        MULT_SPEC,
        "## MODIFIED Requirements\n\n### Requirement: Math\nThe system SHALL do math.\n\n\
         #### Scenario: MATH-001 Adds\n- **WHEN** called with 2 and 3\n\
         - **THEN** it returns 5\n\n\
         #### Scenario: MATH-002 Multiplies\n- **WHEN** called with 2 and 3\n\
         - **THEN** it returns 6\n\n",
    );
    repo.commit("spec: propose mult");

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    assert!(
        stdout_lines(&out).contains(&"renumbered MATH-002 to MATH-003 (Multiplies)"),
        "{out}"
    );
    let mult = read(&repo, MULT_SPEC);
    assert!(
        mult.lines().any(|l| l == "#### Scenario: MATH-001 Adds"),
        "{out}\n{mult}"
    );
    assert!(
        mult.lines()
            .any(|l| l == "#### Scenario: MATH-003 Multiplies"),
        "{out}\n{mult}"
    );
    assert!(!mult.contains("MATH-002"), "{out}\n{mult}");
}

#[test]
fn ids_030_task_lines_follow_the_new_id() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    // MATH-003 and MATH-004 are the change's own and clash with nothing.
    repo.add_change(
        "mult",
        &[
            ("MATH-002", "Multiplies"),
            ("MATH-003", "Multiplies by zero"),
            ("MATH-004", "Multiplies negatives"),
        ],
    );
    let tasks_rel = "openspec/changes/mult/tasks.md";
    let tasks_before = "# Tasks\n\n## 1. Multiply\n\n\
                        - [ ] 1.1 Multiply (MATH-002)\n\
                        - [ ] 1.2 Edge cases (MATH-002..004)\n\
                        \n  Notes: keep it simple.\n";
    repo.write(tasks_rel, tasks_before);
    repo.commit("spec: propose mult");

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");

    // The lines read the new ID, the range is split, and no other byte changes.
    let tasks_after = read(&repo, tasks_rel);
    let expected = tasks_before
        .replace(
            "- [ ] 1.1 Multiply (MATH-002)",
            "- [ ] 1.1 Multiply (MATH-005)",
        )
        .replace(
            "- [ ] 1.2 Edge cases (MATH-002..004)",
            "- [ ] 1.2 Edge cases (MATH-005, MATH-003..004)",
        );
    assert_eq!(tasks_after, expected, "{out}");

    // `renumbered ...` is followed by an indented line per changed file: the delta spec and
    // tasks.md.
    let lines = stdout_lines(&out);
    let at = lines
        .iter()
        .position(|l| *l == "renumbered MATH-002 to MATH-005 (Multiplies)")
        .unwrap_or_else(|| panic!("no renumbered line:\n{out}"));
    let files: Vec<&str> = lines[at + 1..]
        .iter()
        .take_while(|l| l.starts_with(' ') || l.starts_with('\t'))
        .map(|l| l.trim())
        .collect();
    assert!(
        files
            .iter()
            .any(|f| f.contains("changes/mult/specs/math/spec.md")),
        "no indented line for the delta spec under the renumbered line:\n{out}"
    );
    assert!(
        files.iter().any(|f| f.contains("changes/mult/tasks.md")),
        "no indented line for tasks.md under the renumbered line:\n{out}"
    );
}

#[test]
fn ids_031_tests_linked_to_the_branchs_scenario_follow_the_new_id() {
    let repo = forked();
    // `feature`: the change's scenario and two tests linked to it, one by name and one by a
    // `// spec:` comment.
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    let mult_tests = "tests/mult.rs";
    let mult_before = "#[test]\nfn math_002_multiplies() {\n    assert_eq!(2 * 3, 6);\n}\n\n\
                       // spec: MATH-002\n#[test]\nfn multiplies_by_one() {\n    \
                       assert_eq!(7 * 1, 7);\n}\n";
    repo.write(mult_tests, mult_before);
    repo.commit("spec: propose mult");

    // `main`: MATH-002 Subtracts and its test, merged into `feature`.
    let sub_tests = "tests/sub.rs";
    let sub_before = "#[test]\nfn math_002_subtracts() {\n    assert_eq!(5 - 3, 2);\n}\n";
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(sub_tests, sub_before);
    });
    repo.git(&["merge", "-q", "--no-edit", "main"]);

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    assert!(
        stdout_lines(&out).contains(&"renumbered MATH-002 to MATH-003 (Multiplies)"),
        "{out}"
    );

    let mult_after = read(&repo, mult_tests);
    let expected = mult_before
        .replace("fn math_002_multiplies()", "fn math_003_multiplies()")
        .replace("// spec: MATH-002", "// spec: MATH-003");
    assert_eq!(mult_after, expected, "{out}");
    assert!(
        mult_after.contains("fn math_003_multiplies()"),
        "{mult_after}"
    );
    assert!(mult_after.contains("// spec: MATH-003"), "{mult_after}");

    assert_eq!(read(&repo, sub_tests), sub_before, "{out}");
}

/// A vitest suite and a pytest suite over `tests/`, so the trace matcher links JS/TS and
/// Python tests in the fixture.
const JS_PY_CONFIG: &str = "schema = 1\n\n[[package]]\npath = \".\"\nsources = [\"src/**\"]\n\n\
                            [[package.suite]]\nrunner = \"vitest\"\ntests = [\"tests/**/*.test.ts\"]\n\n\
                            [[package.suite]]\nrunner = \"pytest\"\ntests = [\"tests/**/test_*.py\"]\n";

/// The IDS-029 setup with the vitest and pytest suites and `files` written on `feature`, then
/// `main`'s MATH-002 Subtracts merged into `feature`, then `sj ids rebase --base main`.
fn rebase_with_tests(repo: &Repo, files: &[(&str, &str)]) -> String {
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write("specjutsu.toml", JS_PY_CONFIG);
    for (rel, content) in files {
        repo.write(rel, content);
    }
    repo.commit("spec: propose mult");
    on_main(repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
    });
    repo.git(&["merge", "-q", "--no-edit", "main"]);

    let (code, out) = rebase(repo);
    assert_eq!(code, 0, "{out}");
    assert!(
        stdout_lines(&out).contains(&"renumbered MATH-002 to MATH-003 (Multiplies)"),
        "{out}"
    );
    out
}

#[test]
fn ids_040_a_test_linked_through_its_group_follows_the_new_id() {
    let repo = forked();
    let ts = "tests/mult.test.ts";
    let ts_before = "import { describe, it, expect } from \"vitest\";\n\n\
                     describe(\"MATH-002 Multiplies\", () => {\n  it(\"by one\", () => {\n    \
                     expect(7 * 1).toBe(7);\n  });\n});\n";
    let py = "tests/test_mult.py";
    let py_before = "import pytest\n\n\n@pytest.mark.spec(\"MATH-002\")\nclass TestMult:\n    \
                     def test_by_one(self):\n        assert 7 * 1 == 7\n";
    let out = rebase_with_tests(&repo, &[(ts, ts_before), (py, py_before)]);

    let ts_after = read(&repo, ts);
    assert!(
        ts_after.contains("describe(\"MATH-003 Multiplies\""),
        "{ts_after}\n{out}"
    );
    assert_eq!(
        ts_after,
        ts_before.replace(
            "describe(\"MATH-002 Multiplies\"",
            "describe(\"MATH-003 Multiplies\""
        ),
        "{out}"
    );

    let py_after = read(&repo, py);
    assert!(
        py_after.contains("@pytest.mark.spec(\"MATH-003\")"),
        "{py_after}\n{out}"
    );
    assert_eq!(
        py_after,
        py_before.replace(
            "@pytest.mark.spec(\"MATH-002\")",
            "@pytest.mark.spec(\"MATH-003\")"
        ),
        "{out}"
    );
}

#[test]
fn ids_041_a_spec_comment_above_a_doc_block_follows_the_new_id() {
    let repo = forked();
    let ts = "tests/mult.test.ts";
    let before = "import { it, expect } from \"vitest\";\n\n// spec: MATH-002\n\
                  /** Multiplies by one. */\nit(\"multiplies\", () => {\n  \
                  expect(7 * 1).toBe(7);\n});\n";
    let out = rebase_with_tests(&repo, &[(ts, before)]);

    let after = read(&repo, ts);
    assert!(after.contains("// spec: MATH-003"), "{after}\n{out}");
    assert_eq!(
        after,
        before.replace("// spec: MATH-002", "// spec: MATH-003"),
        "{out}"
    );
}

#[test]
fn ids_042_a_link_shared_with_the_bases_test_is_left_and_named() {
    let repo = forked();
    let ts = "tests/math.test.ts";
    let main_ts = "import { describe, it, expect } from \"vitest\";\n\n\
                   describe(\"MATH-002\", () => {\n  it(\"subtracts\", () => {\n    \
                   expect(3 - 1).toBe(2);\n  });\n});\n";
    on_main(&repo, |r| {
        r.write("specjutsu.toml", JS_PY_CONFIG);
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(ts, main_ts);
    });
    repo.git(&["merge", "-q", "--no-edit", "main"]);

    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    let before = main_ts.replace(
        "  });\n});\n",
        "  });\n  it(\"multiplies\", () => {\n    expect(7 * 1).toBe(7);\n  });\n});\n",
    );
    repo.write(ts, &before);
    repo.commit("spec: propose mult");
    let line = before
        .lines()
        .position(|l| l.contains("it(\"multiplies\""))
        .unwrap()
        + 1;

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    assert_eq!(read(&repo, ts), before, "{out}");

    let lines = stdout_lines(&out);
    let head = lines
        .iter()
        .position(|l| *l == "renumbered MATH-002 to MATH-003 (Multiplies)")
        .unwrap_or_else(|| panic!("{out}"));
    let block: Vec<&str> = lines[head + 1..]
        .iter()
        .take_while(|l| l.starts_with("  "))
        .copied()
        .collect();
    let named = format!("  not renumbered: tests/math.test.ts:{line} MATH-002 > multiplies");
    assert!(block.contains(&named.as_str()), "{named}\n{out}");
}

/// Every file under `root` (ignored ones included, `.git` excluded) with its bytes.
fn tree(root: &std::path::Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            if path.is_dir() {
                dirs.push(path);
            } else {
                let rel = path.strip_prefix(root).unwrap().to_path_buf();
                files.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    files
}

#[test]
fn ids_035_a_dry_run_lists_the_renumbers() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");
    repo.write(".specjutsu/ledger/runs.jsonl", "");

    let before = tree(repo.path());
    assert!(
        before.contains_key(std::path::Path::new(".specjutsu/ledger/runs.jsonl")),
        "{:?}",
        before.keys().collect::<Vec<_>>()
    );

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "rebase", "--base", "main", "--dry-run", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(
        stdout
            .lines()
            .any(|l| l == "would renumber MATH-002 to MATH-003 (Multiplies)"),
        "{stdout}\n[stderr]\n{stderr}"
    );
    assert_eq!(out.status.code(), Some(1), "{stdout}\n[stderr]\n{stderr}");
    assert_eq!(tree(repo.path()), before, "the dry run changed a file");
}

#[test]
fn ids_036_an_unknown_base_is_refused() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");

    let before = tree(repo.path());
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["ids", "rebase", "--base", "no-such-branch", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert_eq!(out.status.code(), Some(2), "{stdout}\n[stderr]\n{stderr}");
    assert!(
        format!("{stdout}{stderr}").contains("no-such-branch"),
        "{stdout}\n[stderr]\n{stderr}"
    );
    assert_eq!(tree(repo.path()), before, "the refusal changed a file");
}

#[test]
fn ids_037_a_clash_outside_an_open_change_is_refused() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    repo.add_change("mult", &[]);
    repo.write(
        MULT_SPEC,
        "## ADDED Requirements\n\n### Requirement: Multiply\nThe system SHALL multiply.\n\n\
         #### Scenario: MATH-002 Multiplies\n- **WHEN** called\n- **THEN** it works\n",
    );
    repo.commit("spec: propose mult");
    let archive = Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "archive", "mult", "--force", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    assert!(
        archive.status.success(),
        "archive failed: {}{}",
        String::from_utf8_lossy(&archive.stdout),
        String::from_utf8_lossy(&archive.stderr)
    );
    repo.commit("spec: archive mult");
    let spec = read(&repo, MAIN_SPEC);
    assert!(
        spec.lines()
            .any(|l| l == "#### Scenario: MATH-002 Multiplies"),
        "{spec}"
    );
    assert!(
        !repo.path().join("openspec/changes/mult").exists(),
        "mult is still open"
    );
    assert!(
        std::fs::read_dir(repo.path().join("openspec/changes/archive"))
            .unwrap()
            .any(|e| e.unwrap().file_name().to_string_lossy().ends_with("mult")),
        "mult is not under changes/archive/"
    );

    let before = tree(repo.path());
    let (code, out) = rebase(&repo);

    assert_eq!(code, 2, "{out}");
    assert!(out.contains("MATH-002"), "{out}");
    assert!(out.contains(MAIN_SPEC), "{out}");
    assert!(out.contains("by hand"), "{out}");
    assert_eq!(tree(repo.path()), before, "the refusal changed a file");
}

#[test]
fn ids_044_a_merge_in_progress_is_refused() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "src/lib.rs",
            "pub fn add(a: i32, b: i32) -> i32 { b + a }\n",
        );
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a.wrapping_add(b) }\n",
    );
    repo.commit("spec: propose mult");

    let merge = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
        ])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(["merge", "--no-edit", "main"])
        .current_dir(repo.path())
        .output()
        .unwrap();
    assert!(
        !merge.status.success(),
        "the merge did not stop on a conflict: {}",
        String::from_utf8_lossy(&merge.stdout)
    );
    assert!(
        repo.path().join(".git/MERGE_HEAD").exists(),
        "no merge in progress"
    );
    assert_eq!(
        read(&repo, MAIN_SPEC),
        math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        "main's scenario did not reach the working tree"
    );

    let before = tree(repo.path());
    let (code, out) = rebase(&repo);

    assert_eq!(code, 2, "{out}");
    assert!(out.contains("merge is in progress"), "{out}");
    assert!(out.contains("commit or abort"), "{out}");
    assert_eq!(tree(repo.path()), before, "the refusal changed a file");
}

#[test]
fn ids_046_a_rebase_in_progress_is_refused() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "src/lib.rs",
            "pub fn add(a: i32, b: i32) -> i32 { b + a }\n",
        );
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a.wrapping_add(b) }\n",
    );
    repo.commit("spec: propose mult");

    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.com",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.editor=true",
                "-c",
                "core.autocrlf=false",
            ])
            .args(args)
            .current_dir(repo.path())
            .output()
            .unwrap()
    };
    let rebasing = git(&["rebase", "main"]);
    assert!(
        !rebasing.status.success(),
        "the rebase did not stop on a conflict: {}",
        String::from_utf8_lossy(&rebasing.stdout)
    );
    let marker = git(&["rev-parse", "--git-path", "rebase-merge"]);
    let marker = String::from_utf8_lossy(&marker.stdout)
        .trim_end()
        .to_string();
    assert!(
        repo.path().join(&marker).exists(),
        "no rebase in progress: {marker} is missing"
    );

    let before = tree(repo.path());
    let (code, out) = rebase(&repo);

    assert_eq!(code, 2, "{out}");
    assert!(out.contains("rebase is in progress"), "{out}");
    assert!(out.contains("commit or abort"), "{out}");
    assert_eq!(tree(repo.path()), before, "the refusal changed a file");
}

#[test]
fn ids_058_a_cherry_pick_in_progress_is_refused() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "src/lib.rs",
            "pub fn add(a: i32, b: i32) -> i32 { b + a }\n",
        );
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a.wrapping_add(b) }\n",
    );
    repo.commit("spec: propose mult");

    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.com",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.editor=true",
                "-c",
                "core.autocrlf=false",
            ])
            .args(args)
            .current_dir(repo.path())
            .output()
            .unwrap()
    };
    let picking = git(&["cherry-pick", "main"]);
    assert!(
        !picking.status.success(),
        "the cherry-pick did not stop on a conflict: {}",
        String::from_utf8_lossy(&picking.stdout)
    );
    let marker = git(&["rev-parse", "--git-path", "CHERRY_PICK_HEAD"]);
    let marker = String::from_utf8_lossy(&marker.stdout)
        .trim_end()
        .to_string();
    assert!(
        repo.path().join(&marker).exists(),
        "no cherry-pick in progress: {marker} is missing"
    );
    assert_eq!(
        read(&repo, MAIN_SPEC),
        math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        "main's scenario did not reach the working tree"
    );

    let before = tree(repo.path());
    let (code, out) = rebase(&repo);

    assert_eq!(code, 2, "{out}");
    assert!(out.contains("cherry-pick is in progress"), "{out}");
    assert!(out.contains("commit or abort"), "{out}");
    assert_eq!(tree(repo.path()), before, "the refusal changed a file");
}

/// Runs git in `repo` with a fixture identity, no signing, no editor and no line-ending
/// conversion.
fn fixture_git(repo: &Repo, args: &[&str]) -> std::process::Output {
    std::process::Command::new("git")
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.editor=true",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(repo.path())
        .output()
        .unwrap()
}

/// The path git gives for `name` inside the git dir, relative to the work tree.
fn git_path(repo: &Repo, name: &str) -> String {
    let out = fixture_git(repo, &["rev-parse", "--git-path", name]);
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

#[test]
fn ids_059_a_revert_in_progress_is_refused() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { b + a }\n",
    );
    repo.commit("lib: swap the operands");
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a.wrapping_add(b) }\n",
    );
    repo.commit("lib: wrap the add");

    let reverting = fixture_git(&repo, &["revert", "--no-edit", "HEAD~1"]);
    assert!(
        !reverting.status.success(),
        "the revert did not stop on a conflict: {}",
        String::from_utf8_lossy(&reverting.stdout)
    );
    let marker = git_path(&repo, "REVERT_HEAD");
    assert!(
        repo.path().join(&marker).exists(),
        "no revert in progress: {marker} is missing"
    );

    let before = tree(repo.path());
    let (code, out) = rebase(&repo);

    assert_eq!(code, 2, "{out}");
    assert!(out.contains("revert is in progress"), "{out}");
    assert!(out.contains("commit or abort"), "{out}");
    assert_eq!(tree(repo.path()), before, "the refusal changed a file");
}

#[test]
fn ids_060_a_git_am_in_progress_is_named_as_such() {
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(
            "src/lib.rs",
            "pub fn add(a: i32, b: i32) -> i32 { b + a }\n",
        );
    });
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a.wrapping_add(b) }\n",
    );
    repo.commit("spec: propose mult");

    let patch = fixture_git(&repo, &["format-patch", "-1", "main", "--stdout"]);
    assert!(patch.status.success(), "format-patch failed");
    let patch_rel = git_path(&repo, "main.patch");
    std::fs::write(repo.path().join(&patch_rel), &patch.stdout).unwrap();

    let applying = fixture_git(&repo, &["am", "--3way", &patch_rel]);
    assert!(
        !applying.status.success(),
        "git am did not stop on a conflict: {}",
        String::from_utf8_lossy(&applying.stdout)
    );
    let marker = git_path(&repo, "rebase-apply/applying");
    assert!(
        repo.path().join(&marker).exists(),
        "no git am in progress: {marker} is missing"
    );

    let before = tree(repo.path());
    let (code, out) = rebase(&repo);

    assert_eq!(code, 2, "{out}");
    assert!(out.contains("git am is in progress"), "{out}");
    assert!(!out.contains("rebase is in progress"), "{out}");
    assert!(out.contains("commit or abort"), "{out}");
    assert_eq!(tree(repo.path()), before, "the refusal changed a file");
}

#[test]
fn ids_045_a_duplicate_with_a_base_open_change_renumbers_the_branchs_copy() {
    let repo = forked();
    on_main(&repo, |r| r.add_change("sub", &[("MATH-002", "Subtracts")]));
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");
    repo.git(&["merge", "-q", "--no-edit", "main"]);
    let sub_rel = "openspec/changes/sub/specs/math/spec.md";
    let sub_before = read(&repo, sub_rel);

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");
    let mult = read(&repo, MULT_SPEC);
    assert!(
        mult.lines()
            .any(|l| l == "#### Scenario: MATH-003 Multiplies"),
        "{out}\n{mult}"
    );
    assert!(!mult.contains("MATH-002"), "{out}\n{mult}");
    assert_eq!(read(&repo, sub_rel), sub_before, "{out}");

    let v = gate_json(&repo);
    assert!(
        !failures(&v).iter().any(|f| f.starts_with("duplicate-id")),
        "{out}\n{v}"
    );
}

#[test]
fn ids_061_a_source_comment_that_still_names_the_old_id_is_listed() {
    let repo = forked();
    let sub_rel = "src/sub.rs";
    let sub_before = "// Subtracts (MATH-002).\n";
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        );
        r.write(sub_rel, sub_before);
    });
    let mult_rel = "src/mult.rs";
    let mult_before = "// Multiplies (MATH-002).\n// Not MATH-0021.\n";
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.write(mult_rel, mult_before);
    repo.commit("spec: propose mult");
    repo.git(&["merge", "-q", "--no-edit", "main"]);
    assert_eq!(read(&repo, sub_rel), sub_before, "main was not merged");
    let ledger_rel = ".specjutsu/ledger/old.jsonl";
    let ledger_before = "{\"scenario\":\"MATH-002\"}\n";
    repo.write(ledger_rel, ledger_before);
    assert_eq!(
        repo.git(&["ls-files", "--others", "--exclude-standard", ledger_rel])
            .trim(),
        ledger_rel,
        "git ignores the ledger file"
    );

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");

    let lines = stdout_lines(&out);
    let head = lines
        .iter()
        .position(|l| *l == "renumbered MATH-002 to MATH-003 (Multiplies)")
        .unwrap_or_else(|| panic!("no renumbered line:\n{out}"));
    let under: Vec<&str> = lines[head + 1..]
        .iter()
        .take_while(|l| l.starts_with("  "))
        .map(|l| l.trim())
        .filter(|l| l.contains("still names"))
        .collect();
    assert_eq!(
        under,
        ["still names MATH-002: src/mult.rs:1"],
        "the `still names` lines under the renumbered line:\n{out}"
    );
    assert_eq!(
        out.matches("still names").count(),
        1,
        "a `still names` line elsewhere:\n{out}"
    );

    assert_eq!(read(&repo, mult_rel), mult_before, "{out}");
    assert_eq!(read(&repo, sub_rel), sub_before, "{out}");
    assert_eq!(read(&repo, ledger_rel), ledger_before, "{out}");
}

/// The `<ID> <hash>` lines of an approval file, without the header and date.
fn approval_lines(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter(|l| {
            !l.starts_with('#') && !l.starts_with("approved ") && !l.starts_with("removed ")
        })
        .filter_map(|l| l.split_once(' '))
        .map(|(id, hash)| (id.to_string(), hash.to_string()))
        .collect()
}

#[test]
fn ids_062_a_renumbered_scenario_stays_approved() {
    const APPROVAL: &str = "openspec/changes/mult/approval";
    let repo = forked();
    on_main(&repo, |r| {
        r.write(
            MAIN_SPEC,
            &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
        )
    });
    // A requirement of its own, so the delta validates against the fork's `Math` and can
    // be approved.
    repo.write("openspec/changes/mult/proposal.md", "## Why\n\nTest.\n");
    repo.write(
        MULT_SPEC,
        "## ADDED Requirements\n\n### Requirement: Multiplication\n\
         The system SHALL multiply.\n\n\
         #### Scenario: MATH-002 Multiplies\n- **WHEN** called with 2 and 3\n\
         - **THEN** it returns 6\n\n",
    );
    crate::approved::approve(repo.path(), "mult");
    repo.commit("spec: propose and approve mult");

    let before = approval_lines(&read(&repo, APPROVAL));
    let hash = before
        .iter()
        .find(|(id, _)| id == "MATH-002")
        .map(|(_, h)| h.clone())
        .unwrap_or_else(|| panic!("no MATH-002 line in the approval: {before:?}"));

    let (code, out) = rebase(&repo);
    assert_eq!(code, 0, "{out}");

    // The approval holds MATH-003 with the same hash and no MATH-002 line.
    let after = approval_lines(&read(&repo, APPROVAL));
    assert!(
        after.contains(&("MATH-003".to_string(), hash.clone())),
        "no `MATH-003 {hash}` line in the approval:\n{out}\n{after:?}"
    );
    assert!(
        !after.iter().any(|(id, _)| id == "MATH-002"),
        "the approval still has a MATH-002 line:\n{out}\n{after:?}"
    );

    // The approval is among the changed files listed under the renumbered line.
    let lines = stdout_lines(&out);
    let at = lines
        .iter()
        .position(|l| *l == "renumbered MATH-002 to MATH-003 (Multiplies)")
        .unwrap_or_else(|| panic!("no renumbered line:\n{out}"));
    let files: Vec<&str> = lines[at + 1..]
        .iter()
        .take_while(|l| l.starts_with(' ') || l.starts_with('\t'))
        .map(|l| l.trim())
        .collect();
    assert!(
        files.iter().any(|f| f.contains("changes/mult/approval")),
        "no indented line for the approval under the renumbered line:\n{out}"
    );

    // `sj verify` no longer sees the change's specs as changed since approval.
    let verify = Command::cargo_bin("sj")
        .unwrap()
        .args(["verify", "--fresh", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&verify.stdout),
        String::from_utf8_lossy(&verify.stderr)
    );
    let flagged: Vec<&str> = all
        .lines()
        .filter(|l| l.contains("spec-changed") && l.contains("mult"))
        .collect();
    assert!(
        flagged.is_empty(),
        "mult reported as spec-changed: {flagged:?}\n{all}"
    );
}
