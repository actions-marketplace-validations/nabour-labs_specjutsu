//! GATE-176..178 from specjutsu/changes/archived-exempt: the exemption in a
//! proposal the branch archived still counts; one already on the base does not.

use crate::support;

use std::path::Path;

use assert_cmd::Command;
use support::Repo;

const EXEMPT: &str = "## Why\n\nTidy.\n\nExempt: refactor — pure\n";

fn gate(dir: &Path) -> (Option<i32>, String) {
    let out = Command::cargo_bin("sj")
        .unwrap()
        .current_dir(dir)
        .args(["gate", "--base", "main"])
        .output()
        .unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

fn edit_source(repo: &Repo) {
    repo.write("src/lib.rs", "pub fn changed() {}\n");
}

#[test]
fn gate_176_an_archived_proposals_exemption_still_counts() {
    let repo = Repo::with_lib("");
    repo.branch("feature");
    edit_source(&repo);
    repo.write(
        "openspec/changes/archive/2026-12-18-slug/proposal.md",
        EXEMPT,
    );
    repo.commit("refactor: archive slug");

    let (code, out) = gate(repo.path());
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("gate: pass"), "{out}");
    assert!(out.contains("exempt  refactor"), "{out}");
}

#[test]
fn gate_177_an_archived_proposal_already_on_the_base_exempts_nothing() {
    let repo = Repo::with_lib("");
    repo.write(
        "openspec/changes/archive/2026-01-01-old/proposal.md",
        EXEMPT,
    );
    repo.commit("archive old");
    repo.branch("feature");
    edit_source(&repo);
    repo.commit("no spec");

    let (code, out) = gate(repo.path());
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("unspecified change: src/lib.rs"), "{out}");
}

#[test]
fn gate_178_an_open_changes_proposal_still_exempts_it() {
    let repo = Repo::with_lib("");
    repo.branch("feature");
    edit_source(&repo);
    repo.write("openspec/changes/slug/proposal.md", EXEMPT);
    repo.commit("refactor: slug");

    let (code, out) = gate(repo.path());
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("gate: pass"), "{out}");
    assert!(out.contains("exempt  refactor"), "{out}");
}
