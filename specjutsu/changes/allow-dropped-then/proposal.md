## Why

In `add-sj-retro` (PR #217), the MODIFIED scenario SKILL-086 dropped a THEN clause, which moved
to SKILL-114. The test-writer updated SKILL-086's test to the new THEN, so the test lost an
assertion, and `sj verify` reported `weakened-test … (6 → 5 assertions)` until a later commit
added a `Specjutsu-Allow:` trailer. The `sj-tests` brief never mentions the case (issue #219).

Separately, `sj-retro` says the follow-up branch starts "from the freshly pulled default
branch", which doesn't say which ref; it should name the latest `origin/<default>` after
`git fetch`.

Size: small

## What Changes

- `sj-apply/test-writer-prompt.md` and `single-prompt.md` say that when a MODIFIED scenario
  drops or narrows a THEN clause, so a linked test loses an assertion, the red commit's
  message carries `Specjutsu-Allow: weakened-test <file> › <test> — <reason>`, naming where
  the clause went (for a `[keep]` scenario, in the commit that updates its test), and the
  `DONE` report names the trailer. Any other lost assertion is reported `BLOCKED`.
- `sj-verify` says the user's approval of a MODIFIED scenario that drops or narrows a THEN
  clause is the OK for that test's `weakened-test` trailer, and for no other trailer.
- `sj-retro` starts the follow-up branch from the latest `origin/<default>` after `git fetch`.

## Capabilities

### Modified Capabilities

- `skills`

## Impact

`skills/sj-apply/`, `skills/sj-retro/`, `skills/sj-verify/` and their generated copies under
`crates/sj-adapters/assets/skills/`, `.claude/skills/` and `.agents/skills/`; tests in
`crates/sj-adapters/tests/skills.rs`; `CHANGELOG.md`.
