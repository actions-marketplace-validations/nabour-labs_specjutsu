//! `sj spec approve` scenarios (specjutsu/changes/spec-approval).

use std::path::Path;

use assert_cmd::Command;
use proptest::prelude::*;

fn put(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn sj(root: &Path, args: &[&str]) -> Command {
    let mut c = Command::cargo_bin("sj").unwrap();
    c.arg("spec").args(args).arg("--root").arg(root);
    c.env("SJ_TODAY", "2026-12-19");
    c
}

const AUTH_BASE: &str = "# auth Specification\n\n## Purpose\nSign users in.\n\n## Requirements\n\n### Requirement: Login\nThe system SHALL log users in.\n\n#### Scenario: AUTH-001 Login works\n- **WHEN** asked\n- **THEN** it works\n\n### Requirement: SMS login\nThe system SHALL send a code by SMS.\n\n#### Scenario: AUTH-002 SMS code is sent\n- **WHEN** a user asks for a code\n- **THEN** a code is sent\n";

fn is_hex16(s: &str) -> bool {
    s.len() == 16 && s.chars().all(|c| c.is_ascii_hexdigit())
}

#[test]
fn spec_110_approve_writes_one_line_per_scenario() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "openspec/specs/auth/spec.md", AUTH_BASE);
    put(
        root,
        "openspec/changes/add-oauth-login/proposal.md",
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n",
    );
    put(
        root,
        "openspec/changes/add-oauth-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: OAuth login\nThe system SHALL sign users in with OAuth.\n\n\
         #### Scenario: AUTH-006 Callback returns a session\n- **WHEN** the provider calls back\n- **THEN** the status is 200\n\n\
         #### Scenario: AUTH-005 Redirect to the provider\n- **WHEN** the user picks OAuth\n- **THEN** they are redirected\n",
    );
    put(
        root,
        "openspec/changes/add-oauth-login/tasks.md",
        "# Tasks\n\n- [ ] 1.1 OAuth login (AUTH-005, AUTH-006)\n",
    );
    sj(root, &["validate", "add-oauth-login"])
        .assert()
        .success();
    sj(root, &["check", "add-oauth-login"]).assert().success();

    sj(root, &["approve", "add-oauth-login"])
        .assert()
        .code(0)
        .stdout("approved add-oauth-login: 2 scenarios\n");

    let text =
        std::fs::read_to_string(root.join("openspec/changes/add-oauth-login/approval")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4, "{text}");
    let header = lines[0];
    assert!(
        !header.trim().is_empty()
            && !header.starts_with("approved")
            && !header.starts_with("AUTH-"),
        "first line should be the header: {text}"
    );
    assert_eq!(lines[1], "approved 2026-12-19", "{text}");
    let l5: Vec<&str> = lines[2].split(' ').collect();
    assert_eq!(l5.len(), 2, "{text}");
    assert_eq!(l5[0], "AUTH-005", "{text}");
    assert!(is_hex16(l5[1]), "{text}");
    let l6: Vec<&str> = lines[3].split(' ').collect();
    assert_eq!(l6.len(), 2, "{text}");
    assert_eq!(l6[0], "AUTH-006", "{text}");
    assert!(is_hex16(l6[1]), "{text}");
    assert_ne!(l5[1], l6[1], "{text}");
}

#[test]
fn spec_111_a_removed_requirement_is_part_of_the_approval() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "openspec/specs/auth/spec.md", AUTH_BASE);
    put(
        root,
        "openspec/changes/drop-sms/proposal.md",
        "## Why\n\nSMS is costly.\n\n## What Changes\n\n- Drop SMS login.\n",
    );
    put(
        root,
        "openspec/changes/drop-sms/specs/auth/spec.md",
        "## REMOVED Requirements\n\n### Requirement: SMS login\n\
         **Reason**: SMS is costly.\n**Migration**: sign in with a password.\n",
    );
    put(
        root,
        "openspec/changes/drop-sms/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Remove SMS login (no-scenario: removal only)\n",
    );
    sj(root, &["validate", "drop-sms"]).assert().success();

    sj(root, &["approve", "drop-sms"])
        .assert()
        .success()
        .stdout("approved drop-sms: 0 scenarios\n");

    let text = std::fs::read_to_string(root.join("openspec/changes/drop-sms/approval")).unwrap();
    assert!(
        text.lines().any(|l| l == "removed auth: SMS login"),
        "{text}"
    );
}

/// Render a scenario with chosen line ending, step spacing and blank lines between steps.
fn render(
    name: &str,
    steps: &[(String, String)],
    crlf: bool,
    gaps: &[usize],
    pad: &[usize],
) -> String {
    let nl = if crlf { "\r\n" } else { "\n" };
    let mut s = format!(
        "## ADDED Requirements{nl}{nl}### Requirement: Thing{nl}The system SHALL do it.{nl}{nl}"
    );
    s.push_str(&format!("#### Scenario: AUTH-005 {name}{nl}"));
    for (i, (kw, body)) in steps.iter().enumerate() {
        let sp = " ".repeat(1 + pad.get(i).copied().unwrap_or(0));
        let words: Vec<&str> = body.split(' ').collect();
        s.push_str(&format!("- **{kw}**{sp}{}{nl}", words.join(&sp)));
        for _ in 0..gaps.get(i).copied().unwrap_or(0) {
            s.push_str(nl);
        }
    }
    s
}

proptest! {
    #[test]
    fn spec_112_line_endings_and_spacing_do_not_change_a_scenarios_hash(
        name in "[A-Za-z][A-Za-z ]{0,20}[A-Za-z]",
        bodies in proptest::collection::vec("[a-z0-9]{1,6}( [a-z0-9]{1,6}){0,4}", 2..5),
        crlf in any::<bool>(),
        gaps in proptest::collection::vec(0usize..3, 5),
        pad in proptest::collection::vec(0usize..4, 5),
    ) {
        let mut steps: Vec<(String, String)> = Vec::new();
        for (i, b) in bodies.iter().enumerate() {
            let kw = match i { 0 => "WHEN", 1 => "THEN", _ => "AND" };
            steps.push((kw.to_string(), b.clone()));
        }
        let original = render(&name, &steps, false, &[], &[]);
        let spaced_name = name.replace(' ', "   ");
        let rewrite = render(&spaced_name, &steps, crlf, &gaps, &pad);

        let a = sj_core::authoring::approval::scenario_hashes(&original);
        let b = sj_core::authoring::approval::scenario_hashes(&rewrite);
        prop_assert_eq!(a.len(), 1);
        prop_assert_eq!(&a[0].0, "AUTH-005");
        prop_assert!(is_hex16(&a[0].1));
        prop_assert_eq!(a, b);
    }
}

#[test]
fn spec_113_an_open_question_blocks_approval() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "openspec/specs/auth/spec.md", AUTH_BASE);
    put(
        root,
        "openspec/changes/add-oauth-login/proposal.md",
        "## Why\n\nOAuth login.\n\n## What Changes\n\n- Sign in with OAuth.\n",
    );
    put(
        root,
        "openspec/changes/add-oauth-login/specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: OAuth login\nThe system SHALL sign users in with OAuth.\n\n\
         [NEEDS CLARIFICATION: which providers?]\n\n\
         #### Scenario: AUTH-005 Redirect to the provider\n- **WHEN** the user picks OAuth\n- **THEN** they are redirected\n",
    );
    put(
        root,
        "openspec/changes/add-oauth-login/tasks.md",
        "# Tasks\n\n- [ ] 1.1 OAuth login (AUTH-005)\n",
    );

    let out = sj(root, &["approve", "add-oauth-login"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.lines()
            .any(|l| l
                == "cannot approve add-oauth-login: 1 open question (resolve it with sj-clarify)"),
        "{text}"
    );
    assert!(
        !root
            .join("openspec/changes/add-oauth-login/approval")
            .exists(),
        "{text}"
    );
}

#[test]
fn spec_115_a_change_that_fails_validation_cannot_be_approved() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "openspec/specs/auth/spec.md", AUTH_BASE);
    put(
        root,
        "openspec/changes/drop-sms/proposal.md",
        "## Why\n\nSMS is costly.\n\n## What Changes\n\n- Drop SMS login.\n",
    );
    put(
        root,
        "openspec/changes/drop-sms/specs/auth/spec.md",
        "## REMOVED Requirements\n\n### Requirement: SMS login\n\
         **Migration**: sign in with a password.\n",
    );
    put(
        root,
        "openspec/changes/drop-sms/tasks.md",
        "# Tasks\n\n- [ ] 1.1 Remove SMS login (no-scenario: removal only)\n",
    );

    let v = sj(root, &["validate", "drop-sms"]).output().unwrap();
    let vtext = format!(
        "{}{}",
        String::from_utf8_lossy(&v.stdout),
        String::from_utf8_lossy(&v.stderr)
    );
    assert!(!v.status.success(), "validate should fail: {vtext}");
    let error = "REMOVED requirement SMS login needs **Reason** and **Migration**";
    assert!(vtext.contains(error), "{vtext}");

    let out = sj(root, &["approve", "drop-sms"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.lines()
            .any(|l| l.starts_with("cannot approve drop-sms: ")
                && l.contains(error)
                && l.contains("sj spec validate drop-sms")),
        "{text}"
    );
    assert!(
        !root.join("openspec/changes/drop-sms/approval").exists(),
        "{text}"
    );
}

#[test]
fn spec_116_an_unknown_change_cannot_be_approved() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "openspec/specs/auth/spec.md", AUTH_BASE);

    let out = sj(root, &["approve", "nope"]).output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.lines()
            .any(|l| l
                == "cannot approve nope: no open change nope (sj spec list shows open changes)"),
        "{text}"
    );
}
