//! IDS-029 to IDS-036 (specjutsu/changes/ids-rebase): `sj ids rebase --base <ref>` renumbers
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
