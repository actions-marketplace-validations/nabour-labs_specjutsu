## ADDED Requirements

### Requirement: Reviewers accept an assertion a MODIFIED scenario dropped
The installed `sj-apply/task-reviewer-prompt.md` and `re-review-prompt.md` SHALL each say that a
lost assertion is not a finding when the commit carries a
`Specjutsu-Allow: weakened-test <file> › <test> — <reason>` trailer, its MODIFIED scenario
dropped or narrowed that THEN clause, and the reason names where the clause went, and that any
other weaker assertion stays a finding.

#### Scenario: SKILL-133 A reviewer does not flag an allowed dropped THEN clause
- **WHEN** the installed `sj-apply/task-reviewer-prompt.md` and `re-review-prompt.md` are read
- **THEN** each says a lost assertion with `Specjutsu-Allow: weakened-test <file> › <test> — <reason>` is not a finding when its MODIFIED scenario dropped or narrowed that THEN clause and the reason names where the clause went
- **AND** each says any other weaker assertion stays a finding
