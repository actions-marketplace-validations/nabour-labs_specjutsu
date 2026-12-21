## Why

`allow-dropped-then` (issue #219) told the test-writer and single worker to put a
`Specjutsu-Allow: weakened-test` trailer in the red commit when a MODIFIED scenario drops or
narrows a THEN clause (SKILL-131), and told `sj-verify` the user's approval of that scenario is
the OK for the trailer (SKILL-132). Its final review found the two reviewer prompts weren't
told: the re-review prompt lists "a weaker assertion" as a new problem with no exception, so a
reviewer flags the very assertion the other skills allow.

Size: small

## What Changes

- `sj-apply/task-reviewer-prompt.md` and `re-review-prompt.md` say a lost assertion is not a
  finding when the commit carries `Specjutsu-Allow: weakened-test <file> › <test> — <reason>`,
  its MODIFIED scenario dropped or narrowed that THEN clause, and the reason names where the
  clause went. Any other weaker assertion stays a finding.

## Capabilities

### Modified Capabilities

- `skills`

## Impact

`skills/sj-apply/` and its generated copies under `crates/sj-adapters/assets/skills/`,
`.claude/skills/` and `.agents/skills/`; a test in `crates/sj-adapters/tests/skills.rs`;
`CHANGELOG.md`.
