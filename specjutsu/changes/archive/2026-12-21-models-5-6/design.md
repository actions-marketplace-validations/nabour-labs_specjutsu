## Context

`Stage::recommended()` holds the balanced set and `ORCHESTRATE_RECOMMENDED` the orchestrator's
suggested settings. Every default and commented block is made from these two.

## Goals / Non-Goals

**Goals:**
- Every default that names Opus 5.5 or Sonnet 5.5 names 5.6.

**Non-Goals:**
- Efforts, Fable 5.2 and Haiku 5.5 don't change.
- `sj` doesn't rewrite model names a project lists in its own `specjutsu.toml`.
- Scenarios and tests that use a 5.5 model only as sample input (CONF-081 and the `sj usage`
  tests) stay as they are, and so do archived changes.

## Decisions

- **Keep full model IDs.** Rejected: the aliases `opus` and `sonnet`, which follow new versions by
  themselves but would change a project's model without an `sj` upgrade.

## Risks / Trade-offs

- [An account or provider without the 5.6 models can't run the default stages] → set the stage's
  `model` in `[models]`, or `model = "inherit"`.
