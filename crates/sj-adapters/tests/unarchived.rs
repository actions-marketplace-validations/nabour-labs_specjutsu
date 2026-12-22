//! The `unarchived` failure in the `sj-apply` and `sj-finish` skills
//! (specjutsu/changes/report-unarchived-change).

/// The section of a shipped skill from `heading` to the next `## ` heading, whitespace flattened.
fn section(skill: &str, heading: &str) -> String {
    let (_, text) = sj_adapters::claude::SKILLS
        .iter()
        .find(|(name, _)| *name == skill)
        .unwrap();
    let text = sj_adapters::claude::generated(text);

    let start = text
        .find(heading)
        .unwrap_or_else(|| panic!("{skill} has no `{heading}` section"));
    let body = &text[start + heading.len()..];
    let end = body.find("\n## ").unwrap_or(body.len());
    body[..end].split_whitespace().collect::<Vec<_>>().join(" ")
}

// spec: SKILL-142
#[test]
fn skill_142_the_gate_step_explains_the_unarchived_failure() {
    let section = section("sj-apply", "## Gate, once");

    let want =
        "An `unarchived` failure is expected here: `sj-finish` archives after the final review.";
    assert!(
        section.contains(want),
        "the `## Gate, once` section does not say {want:?}: {section}"
    );
}

// spec: SKILL-145
#[test]
fn skill_145_the_archive_step_names_the_setting_for_archiving_after_the_merge() {
    let section = section("sj-finish", "## 2. Archive");

    let want = "If the project archives after merge instead, set `[gate] unarchived = \"warn\"` in `specjutsu.toml` and do this step on the default branch once the PR has merged.";
    assert!(
        section.contains(want),
        "the `## 2. Archive` section does not say {want:?}: {section}"
    );
}
