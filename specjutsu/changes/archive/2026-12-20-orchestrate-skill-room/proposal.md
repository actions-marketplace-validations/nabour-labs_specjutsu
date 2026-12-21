## Why

`sj-orchestrate/SKILL.md` is at 6,000 of its 6,000-byte body limit (#220). Three changes in a row
(#214, #215, #216) had to shorten existing sentences to fit new rules, one of those cuts lost rules
that only review caught, and `add-sj-retro` (#217) went over the limit with a one-line change.
Every further change to the orchestrator has to cut something first.

## What Changes

- The "Feature done" and "End of the batch" steps move, unchanged, into a new reference file
  `sj-orchestrate/finish.md`, as `intake.md`, `usage.md` and `model.md` already are.
- `SKILL.md` keeps both headings, each with one paragraph naming `finish.md`. Its body drops from
  6,000 to about 5,250 bytes.
- `sj init` and `sj update` install `finish.md` with the other reference files.
- The orchestrator's behaviour doesn't change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`: SKILL-077, SKILL-078, SKILL-085, SKILL-094 and SKILL-116 now read the moved steps in
  `finish.md`; SKILL-115's requirement now names `finish.md`; SKILL-130 adds the file.

## Impact

- `skills/sj-orchestrate/SKILL.md`, a new `skills/sj-orchestrate/finish.md`, their copies under
  `crates/sj-adapters/assets/` and `.claude/skills/`, and `CLAUDE_REFERENCES` in
  `crates/sj-adapters/src/claude.rs`.
- The tests of the five scenarios in `crates/sj-adapters/tests/skills.rs`.
- README and CHANGELOG.
