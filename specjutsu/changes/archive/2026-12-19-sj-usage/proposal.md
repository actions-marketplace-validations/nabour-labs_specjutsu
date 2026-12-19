## Why

Nothing in specjutsu reports what a change cost in model tokens. `sj gain` counts bytes of command
output saved, not tokens spent. Without a cost report there is no way to tell whether a `[models]`
setting, a `review:` setting or a per-agent tool limit is worth its price, and the planned
orchestrator skill has nothing to record when it archives a feature's session.

Claude Code already writes every API call's token usage into its session transcripts. `sj usage`
reads those files for this repository only, totals the tokens, and breaks them down by stage
(main conversation, `sj-tests`, `sj-implement`, `sj-single`, `sj-review`, `sj-finish`), by model
and by task. specjutsu still never calls a model: it only reads files that are already on disk.

## What Changes

- New command `sj usage [<change>]`: input, output, cache-write and cache-read tokens and the API
  call count, per stage, per model and per task, with a total.
- Selection: by change (its branches found from the `sj` commands the transcripts ran for it), by
  `--branch` (repeatable), by `--session` (repeatable), and `--since`. With none, the current branch.
- `--json` prints one stable JSON object (format `v: 1`) for scripts and the orchestrator skill.
- Tokens only: no dollar figures and no price table.
- v1 reads Claude Code transcripts, behind a small reader interface so other agents can be added.
- Reads only this repository's (and its worktrees') transcript folders and never prints message text.
- README, `site/manual.html`, `docs/` command lists and CHANGELOG describe the command.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: the `sj usage` token report.

## Impact

- `crates/sj-core`: a new `usage` module (records, the Claude Code transcript reader, selection,
  totals).
- `crates/sj-cli`: the `usage` subcommand and its flags; shell completions follow from clap.
- No new dependencies. Nothing is written; transcripts are read only.
- Docs: README command reference, `site/manual.html`, `docs/` pages that list commands, CHANGELOG.
