## Why

Each feature that `sj-orchestrate` lands leaves evidence of what went badly: tests that went
red more than once, tasks that took several review rounds, subagents that reported `BLOCKED`
or `NEEDS_CONTEXT`, questions `sj-clarify` had to ask. Once the session is archived, nobody
reads it. A short retro before archiving turns that into concrete proposals for the next
batch, applied only when the user says yes.

Generated skills are overwritten by `sj update` (or frozen once hand-edited), so a retro must
not edit them. Its proposals belong in what the project owns, and lessons about specjutsu's own
skills belong upstream as an issue.

## What Changes

- New reference `sj-orchestrate/retro.md`, run for each merged feature after the merge and
  before its usage is recorded and its session archived.
- The retro reads the feature's `sj ledger`, its review rounds (`fix(<ID>)` commits and
  `CHANGES_REQUESTED` verdicts), the subagent statuses `BLOCKED` and `NEEDS_CONTEXT`, the
  `sj-clarify` questions and the feature session's final report.
- It proposes changes to project-owned things only: `specjutsu/principles.md` (through
  `sj-principles`), `[models]`, `[review]` and the project's templates. It never edits files
  that `sj update` generates.
- Lessons about specjutsu's own skills or agents go into an issue-ready report in the batch
  record. Filing it is an outward action and needs a yes.
- Nothing is applied without the user's yes for that proposal.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`: the retro step of `sj-orchestrate`.

## Impact

- `skills/sj-orchestrate/retro.md` (new) and a step in `skills/sj-orchestrate/SKILL.md`, both
  copied to `crates/sj-adapters/assets/skills/sj-orchestrate/`.
- `crates/sj-adapters/src/claude.rs`: `retro.md` added to `CLAUDE_REFERENCES`.
- Builds on `add-sj-orchestrate`; lands after it.
- Docs: README (orchestrator section), `site/manual.html`, `docs/skill-evals.md`, CHANGELOG.
