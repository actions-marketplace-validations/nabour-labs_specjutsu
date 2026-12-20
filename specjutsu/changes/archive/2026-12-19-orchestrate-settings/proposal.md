## Why

`sj-orchestrate` (change `add-sj-orchestrate`) records every feature's token usage with `sj usage`
before it archives the session, and its own usage at the end of a batch. There is no way to turn
that off. Reading transcripts for usage is not something every project wants, and the user asked for
it to be a setting that is off unless turned on. The orchestrator also has no settings of its own:
its parallel limit comes only from the user's start words, and a per-feature token budget, a backlog
file and a GitHub issue label (change `orchestrate-intake`) have nowhere to live.

## What Changes

- New `[orchestrate]` table in `specjutsu.toml`: `usage` (true or false, default false),
  `token_budget` (tokens per feature, only with `usage = true`), `backlog` (a file path) and
  `issue_label` (a GitHub label). Validated on load like every table; `sj doctor` reports errors.
- `sj-orchestrate` reads `[orchestrate]` at start. With `usage` false (the default) it runs no
  `sj usage` and records no usage, neither per feature nor for itself. With `usage = true` it
  records usage as it does today.
- With `usage = true` and a `token_budget`, it checks each running feature's tokens when it wakes
  and holds a feature over budget, asking the user whether to go on.
- README, `site/manual.html`, `docs/` and CHANGELOG describe the table.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config`: `[orchestrate]`.
- `skills`: sj-orchestrate records usage only when `usage = true`, and keeps to the budget.

## Impact

- `crates/sj-core/src/config.rs`: the table, its defaults and errors.
- `skills/sj-orchestrate/SKILL.md` (and its synced and installed copies), skill text tests.
- Changes the behaviour `add-sj-orchestrate` SKILL-077 and its end-of-batch step describe; see
  design.md for the ordering.
