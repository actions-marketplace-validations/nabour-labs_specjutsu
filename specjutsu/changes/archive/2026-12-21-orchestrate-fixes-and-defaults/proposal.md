## Why

`sj-orchestrate` already sorts work into features and fixes, but the fix path is thin. It scaffolds
the fix with `sj spec new --small`, so the change is not a bug change (no `Kind: bug`, no
`[keep]` check), the root cause `sj-debug` found is written nowhere the apply stage reads, a fix's
expected files are unknown before the cause is found, and "after 3 failed fixes" tells the
session to talk to the user, which a feature session never does. Nothing says plainly that
features and fixes run side by side in one batch.

The recommended stage models are also out of date. The cost-balanced set this repository moved to
(PR #225: Sonnet for tests and implement, Opus at medium effort for review, Opus for explore, two
review rounds) is cheaper for the same accuracy, but `sj init`, `sj adopt` and every doc page
still recommend the older set and three rounds.

## What Changes

- `sj-orchestrate/SKILL.md`: a batch may run features and fixes at once; a fix is scheduled like a
  feature; a fix's expected files are the area its report points at until its `Files:` line.
- `sj-orchestrate/feature-brief.md`: the fix path runs `sj-debug` phases 1 to 3, scaffolds with
  `sj spec new --small --bug`, records the root cause in `proposal.md`, writes a reproduction and
  a `[keep]` scenario, fixes test-first at the root cause, sends a `QUESTION` after 3 failed fixes
  or when no cause is found, and explains the fix in the PR body.
- `sj init` and `sj adopt` recommend explore `claude-opus-5-5`/high, tests `claude-sonnet-5-5`/high,
  review `claude-opus-5-5`/medium, implement `claude-sonnet-5-5`/medium, finish
  `claude-sonnet-5-5`/low. **BREAKING** (defaults): `[review] max_rounds` defaults to 2, not 3.
- The README, the website's manual and its front page show the new defaults and document running
  features and fixes together, and the fix path from report to merge.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`: the orchestrator's mixed batches and its fix path; sj-apply's default round limit.
- `config`: the recommended stage models; the `max_rounds` default.
- `loop`: `sj next`'s `review:` line shows 2 rounds by default.

## Impact

`crates/sj-adapters/src/stages.rs` (recommended models, `MAX_ROUNDS`), `crates/sj-adapters/src/skills.rs`
(the round-limit check), the `sj-orchestrate` and `sj-apply` skill assets and their installed
copies, tests under `crates/*/tests`, `README.md`, `site/manual.html`, `site/index.html`,
`CHANGELOG.md`. A project with no `[review]` table gets two review rounds instead of three.
