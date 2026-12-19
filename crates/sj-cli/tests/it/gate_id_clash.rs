//! GATE-099 to GATE-103 and GATE-186 (specjutsu/changes/gate-id-clash, ids-rebase): an ID the
//! branch adds that the base branch took after the fork fails the gate, with the next free ID.

use crate::support;

use assert_cmd::Command;
use support::{spec_md, Repo};

pub(crate) const MAIN_SPEC: &str = "openspec/specs/math/spec.md";

/// A main spec file for the `math` capability with the given scenarios.
pub(crate) fn math_spec(scenarios: &[(&str, &str)]) -> String {
    let mut s = String::from(
        "# math Specification\n\n## Purpose\nMath.\n\n## Requirements\n\n\
         ### Requirement: Math\nThe system SHALL do math.\n\n",
    );
    for (id, name) in scenarios {
        s.push_str(&format!(
            "#### Scenario: {id} {name}\n- **WHEN** called\n- **THEN** it works\n\n"
        ));
    }
    s
}

/// The 1-based line of the `#### Scenario: <id> ` heading in `content`.
fn heading_line(content: &str, id: &str) -> usize {
    let prefix = format!("#### Scenario: {id} ");
    content
        .lines()
        .position(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("no heading for {id} in:\n{content}"))
        + 1
}

/// A repo on `main` with `MATH-001` in the math spec, and branch `feature` forked from it.
/// Leaves `feature` checked out.
pub(crate) fn forked() -> Repo {
    let repo = Repo::with_lib("pub fn add(a: i32, b: i32) -> i32 { a + b }\n");
    repo.write(MAIN_SPEC, &math_spec(&[("MATH-001", "Adds")]));
    repo.commit("spec: math");
    repo.branch("feature");
    repo
}

/// Commit `edit` on `main` after the fork, then return to `feature`.
pub(crate) fn on_main(repo: &Repo, edit: impl FnOnce(&Repo)) {
    repo.git(&["checkout", "-q", "main"]);
    edit(repo);
    repo.commit("main: after the fork");
    repo.git(&["checkout", "-q", "feature"]);
}

/// `sj gate --base main --json` on `repo`.
pub(crate) fn gate_json(repo: &Repo) -> serde_json::Value {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["gate", "--base", "main", "--json", "--root"])
        .arg(repo.path())
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)))
}

pub(crate) fn failures(v: &serde_json::Value) -> Vec<String> {
    v["failures"]
        .as_array()
        .unwrap_or_else(|| panic!("no failures array: {v}"))
        .iter()
        .map(|f| f.as_str().unwrap().to_string())
        .collect()
}

/// The fix hint `sj gate` gives for the failure line `failure`.
fn fix_hint(v: &serde_json::Value, failure: &str) -> String {
    v["fixes"][failure]["hint"]
        .as_str()
        .unwrap_or_else(|| panic!("no fix for {failure:?}: {v}"))
        .to_string()
}

#[test]
fn gate_099_an_id_the_base_branch_took_after_the_fork_fails_the_gate() {
    let repo = forked();
    let main_content = math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]);
    on_main(&repo, |r| r.write(MAIN_SPEC, &main_content));
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");

    let v = gate_json(&repo);
    let line = heading_line(&main_content, "MATH-002");
    let expected =
        format!("id-taken MATH-002 (main: openspec/specs/math/spec.md:{line} Subtracts)");
    assert!(failures(&v).contains(&expected), "want {expected:?} in {v}");
    assert_eq!(v["pass"], false, "{v}");
    assert_eq!(
        fix_hint(&v, &expected),
        "renumber MATH-002 to MATH-003: run sj ids rebase --base main",
        "{v}"
    );
}

#[test]
fn gate_186_several_clashes_are_named_distinct_ids() {
    let repo = forked();
    let main_content = math_spec(&[
        ("MATH-001", "Adds"),
        ("MATH-002", "Subtracts"),
        ("MATH-003", "Squares"),
    ]);
    on_main(&repo, |r| r.write(MAIN_SPEC, &main_content));
    repo.add_change(
        "mult",
        &[("MATH-002", "Multiplies"), ("MATH-003", "Divides")],
    );
    repo.commit("spec: propose mult");

    let v = gate_json(&repo);
    let taken_002 = format!(
        "id-taken MATH-002 (main: openspec/specs/math/spec.md:{} Subtracts)",
        heading_line(&main_content, "MATH-002")
    );
    let taken_003 = format!(
        "id-taken MATH-003 (main: openspec/specs/math/spec.md:{} Squares)",
        heading_line(&main_content, "MATH-003")
    );
    let failures = failures(&v);
    assert!(failures.contains(&taken_002), "want {taken_002:?} in {v}");
    assert!(failures.contains(&taken_003), "want {taken_003:?} in {v}");
    let hint_002 = fix_hint(&v, &taken_002);
    let hint_003 = fix_hint(&v, &taken_003);
    assert!(hint_002.contains("MATH-004"), "{hint_002}");
    assert!(hint_003.contains("MATH-005"), "{hint_003}");
}

#[test]
fn gate_100_an_id_an_open_change_on_the_base_branch_took_fails_the_gate() {
    let repo = forked();
    on_main(&repo, |r| r.add_change("sub", &[("MATH-002", "Subtracts")]));
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");

    let v = gate_json(&repo);
    let line = heading_line(&spec_md(&[("MATH-002", "Subtracts")]), "MATH-002");
    let expected = format!(
        "id-taken MATH-002 (main: openspec/changes/sub/specs/math/spec.md:{line} Subtracts)"
    );
    assert!(failures(&v).contains(&expected), "want {expected:?} in {v}");
    assert_eq!(v["pass"], false, "{v}");
}

#[test]
fn gate_102_the_same_scenario_on_both_sides_is_not_a_clash() {
    // Both sides add MATH-002 Subtracts with the same steps: no clash. As a control, both
    // sides also add a different MATH-003, which must clash; that proves the gate compared
    // the branch with main's tip, so the absence of a MATH-002 failure means something.
    let repo = forked();
    let main_content = math_spec(&[
        ("MATH-001", "Adds"),
        ("MATH-002", "Subtracts"),
        ("MATH-003", "Divides"),
    ]);
    on_main(&repo, |r| r.write(MAIN_SPEC, &main_content));
    repo.write(
        MAIN_SPEC,
        &math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]),
    );
    repo.add_change("mult", &[("MATH-003", "Multiplies")]);
    repo.commit("spec: subtracts, propose mult");

    let v = gate_json(&repo);
    let failures = failures(&v);
    let control = format!(
        "id-taken MATH-003 (main: openspec/specs/math/spec.md:{} Divides)",
        heading_line(&main_content, "MATH-003")
    );
    assert!(
        failures.contains(&control),
        "control: want {control:?} in {v}"
    );
    assert!(
        !failures
            .iter()
            .any(|f| f.contains("MATH-002")
                && (f.contains("id-taken") || f.contains("duplicate-id"))),
        "{v}"
    );
}

#[test]
fn gate_103_the_next_free_id_counts_both_sides_and_their_archives() {
    let repo = forked();
    let main_content = math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]);
    on_main(&repo, |r| {
        r.write(MAIN_SPEC, &main_content);
        r.write(
            "openspec/changes/archive/2026-01-01-sqrt/specs/math/spec.md",
            &spec_md(&[("MATH-006", "Square roots")]),
        );
    });
    repo.add_change(
        "mult",
        &[("MATH-002", "Multiplies"), ("MATH-004", "Powers")],
    );
    repo.commit("spec: propose mult");

    let v = gate_json(&repo);
    let expected = format!(
        "id-taken MATH-002 (main: openspec/specs/math/spec.md:{} Subtracts)",
        heading_line(&main_content, "MATH-002")
    );
    assert!(failures(&v).contains(&expected), "want {expected:?} in {v}");
    let hint = fix_hint(&v, &expected);
    assert!(hint.contains("MATH-007"), "{hint}");
    assert!(
        !hint.contains("MATH-003") && !hint.contains("MATH-005"),
        "{hint}"
    );
}

#[test]
fn gate_101_a_duplicate_id_at_head_fails_the_gate() {
    let repo = forked();
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");
    let main_content = math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]);
    on_main(&repo, |r| r.write(MAIN_SPEC, &main_content));
    repo.git(&["merge", "-q", "--no-edit", "main"]);

    let v = gate_json(&repo);
    let expected = format!(
        "duplicate-id MATH-002 (openspec/specs/math/spec.md:{} and \
         openspec/changes/mult/specs/math/spec.md:{})",
        heading_line(&main_content, "MATH-002"),
        heading_line(&spec_md(&[("MATH-002", "Multiplies")]), "MATH-002"),
    );
    assert!(failures(&v).contains(&expected), "want {expected:?} in {v}");
    assert_eq!(v["pass"], false, "{v}");
    assert!(fix_hint(&v, &expected).contains("MATH-003"), "{v}");
}

#[test]
fn loop_108_sj_verify_reports_an_id_the_base_branch_took() {
    let repo = forked();
    let main_content = math_spec(&[("MATH-001", "Adds"), ("MATH-002", "Subtracts")]);
    on_main(&repo, |r| r.write(MAIN_SPEC, &main_content));
    repo.add_change("mult", &[("MATH-002", "Multiplies")]);
    repo.commit("spec: propose mult");

    let out = Command::cargo_bin("sj")
        .unwrap()
        .args(["verify", "--base", "main", "--root"])
        .arg(repo.path())
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    let expected = format!(
        "id-taken MATH-002 (main: openspec/specs/math/spec.md:{} Subtracts)",
        heading_line(&main_content, "MATH-002")
    );
    let at = lines
        .iter()
        .position(|l| *l == expected)
        .unwrap_or_else(|| panic!("no {expected:?} line in:\n{out}"));
    assert!(
        lines
            .get(at + 1)
            .is_some_and(|l| l.starts_with("        fix: renumber MATH-002 to MATH-003")),
        "no fix line after the id-taken line in:\n{out}"
    );
}
