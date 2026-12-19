## Why

The Claude Code adapter writes five subagents under `.claude/agents/` with only `name`,
`description`, `model` and `effort` in their frontmatter. With no `tools:` line Claude Code
gives each of them every tool the session has, MCP tools included. So the reviewer's "Don't
edit files" rule is a sentence in a prompt: nothing stops `sj-review` from editing the code it
is meant to judge with fresh eyes, and a reviewer that edits is no longer an independent check.

Claude Code lets an agent file name the tools the agent may use. Writing that line from
specjutsu makes the rule something the tool holds: the reviewer gets no edit tools at all, and
no agent gets tools its stage never uses, such as starting subagents or calling MCP servers.

## What Changes

- Each generated agent in `.claude/agents/` gets a `tools:` frontmatter line, after
  `description` and before `model`, naming the tools its stage needs (see design.md).
- `sj-review` gets no Edit, Write or NotebookEdit. It keeps Bash, because it runs
  `sj verify`, `sj next --brief` and `git diff`, so it is not fully read-only.
- No agent gets the tool that starts subagents, or any MCP tool.
- `sj update` rewrites unedited agent files to add the line; hand-edited ones are kept, as
  today, and `--force` rewrites them.
- No new config: the tool lists are fixed per agent in this version.

This makes no claim about tokens. A shorter tool list may shrink each subagent's start-up
context, but that is unmeasured; measuring it is a follow-up, not a goal of this change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `adapters`: the Claude Code subagent requirement gains the `tools:` line and its lists.

## Impact

- `crates/sj-adapters/src/claude.rs`: `AGENTS` and `agent_source` write the `tools:` line.
- `crates/sj-cli/tests/it/stage_models.rs`: tests for the new scenarios.
- The agent bodies in `crates/sj-adapters/assets/claude/agents/` do not change (the
  `sj-finish.md` body is being changed by the finish-asks-before-outward change).
- Docs: README (generated subagents, Models per stage), `site/manual.html`, CHANGELOG.
- Other adapters write no agent files and are out of scope.
- Existing projects: the next `sj update` rewrites each unedited agent file once.
