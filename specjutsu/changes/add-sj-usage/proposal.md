## Why

Nothing in specjutsu reports what a change cost to build. `sj gain` counts the bytes the loop
commands saved, not the tokens the agent spent. A batch run by the coming `sj-orchestrate`
skill needs the tokens of each feature's session and subagents, recorded before the session is
archived, and a user comparing `[models]` settings needs the same numbers for a single branch.

Claude Code already writes every request's token usage to its transcripts under
`~/.claude/projects/`, with the git branch the session was on. specjutsu never calls an LLM,
but it can read those files.

## What Changes

- New command `sj usage`: the tokens Claude Code sessions spent, read from transcripts and
  grouped by model, for one or more git branches (default: the current one). Subagent
  transcripts count. Input, cache write, cache read and output tokens are printed first.
- `--prices <file>` (default `.specjutsu/prices.toml` when it exists) adds a dollar column from
  a price file the user maintains. specjutsu ships no prices.
- `--json`, `--since`, `--session` and `--transcripts <dir>` (for other config folders and tests).

## Capabilities

### New Capabilities

### Modified Capabilities

- `loop`: adds the `sj usage` requirement next to `sj gain`.

## Impact

- `crates/sj-core/src/usage.rs` (new), `crates/sj-cli/src/main.rs` (subcommand).
- No new dependency: `serde_json` and `toml` are already used.
- Reads `~/.claude/projects/**` read-only. Writes nothing.
- Docs: README (command list, new section), `site/manual.html`, CHANGELOG.
