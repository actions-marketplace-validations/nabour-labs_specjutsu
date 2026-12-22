//! The `unarchived` failure in the `sj-apply` skill (specjutsu/changes/report-unarchived-change).

// spec: SKILL-142
#[test]
fn skill_142_the_gate_step_explains_the_unarchived_failure() {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == "sj-apply")
        .unwrap();
    let text = sj_adapters::claude::generated(text);

    // The `## Gate, once` section: from its heading to the next `## ` heading.
    let start = text
        .find("## Gate, once")
        .expect("sj-apply has no `## Gate, once` section");
    let body = &text[start + "## Gate, once".len()..];
    let end = body.find("\n## ").unwrap_or(body.len());
    let section = body[..end].split_whitespace().collect::<Vec<_>>().join(" ");

    let want =
        "An `unarchived` failure is expected here: `sj-finish` archives after the final review.";
    assert!(
        section.contains(want),
        "the `## Gate, once` section does not say {want:?}: {section}"
    );
}
