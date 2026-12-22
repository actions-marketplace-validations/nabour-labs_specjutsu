## Why

With `usage = true` in `[orchestrate]`, the orchestrator follows `sj-orchestrate/usage.md`, which runs
`sj usage` in three places: for each finished feature, for the token budget each time it wakes, and
for itself at the end of the batch. None of them says what to do when the command can't run. `sj`
0.7.1 answers `unrecognized subcommand 'usage'`
(`specjutsu/changes/archive/2026-12-21-reviewers-allow-dropped-then/retro.md`), and an orchestrator
that gets this has to guess: stop the batch, hold features, or leave a session unarchived because its
usage isn't recorded. The plan review of `retro-without-usage`, which fixed the same gap in
`sj-retro`, found this one.

**Root cause:** the sections `## Each feature`, `## The token budget` and `## The orchestrator` of
`skills/sj-orchestrate/usage.md` assume `sj usage` exists and succeeds. A skill can be newer than the
installed `sj`: `sj usage` first shipped in 0.8.0 (`git grep 'Usage {' <tag> -- crates/sj-cli/src/main.rs`
finds nothing at the `v0.7.1` and `v0.7.2` tags, and the command at `v0.8.0`).

**Why the tests missed it:** SKILL-116 and SKILL-117 check that `usage.md` runs `sj usage` and holds
a feature over the budget. Neither looks at a run that can't happen.

Kind: bug

Size: small

## Current Behaviour

- `usage.md` says nothing about a missing or failing `sj usage`, for any of its three uses.

## Expected Behaviour

- `usage.md` says to carry on without usage when `sj usage` is missing (it was added in sj 0.8.0) or
  fails: the feature is recorded without usage and its session archived, the user is told once that
  the token budget can't be checked and no feature is held for it, and the batch still ends with the
  totals it has.

## Unchanged Behaviour

- When `sj usage` works, a feature over `token_budget` is held and goes on only on the user's answer.

## Impact

`skills/sj-orchestrate/usage.md` and its copies under `crates/sj-adapters/assets/skills/` and
`.claude/skills/` (`.agents/skills/` has no `sj-orchestrate`: it is Claude-only); tests in
`crates/sj-adapters/tests/orchestrate.rs`, whose `embedded` helper reads any `sj-orchestrate` file
(not `skills.rs`, where SKILL-116 and SKILL-117 are, because a parallel fix will edit it); one
sentence in the "Settings" item of `README.md`; `CHANGELOG.md`.
