## Context

`agent_source` in `crates/sj-adapters/src/claude.rs` writes each stage agent's frontmatter as
`name`, `description`, `model` and, when the stage sets one, `effort`. With no `tools:` line,
Claude Code gives a subagent every tool the session has, MCP tools included. The agent bodies
in `crates/sj-adapters/assets/claude/agents/` state the limits in words: `sj-review` says
"Don't edit files", the writers say not to start subagents. Nothing enforces them.

What Claude Code accepts, from the subagent docs
(<https://code.claude.com/docs/en/sub-agents.md>, checked 2026-12-18):

- `tools:` is an allowlist, written as a comma-separated string (`Read, Grep, Bash`) or a
  YAML list. Left out, the subagent inherits every tool of the main conversation, built-in
  and MCP.
- `disallowedTools:` is a denylist in the same format. With both set, the denylist is
  applied first and `tools` is resolved against what remains.
- With `tools:` set, MCP tools are dropped unless listed; `mcp__<server>__*` lists one
  server's tools.
- The tool that starts subagents is `Agent`. Subagents may start their own, up to three
  levels deep, unless `Agent` is left out of `tools`.
- A subagent invokes skills through the `Skill` tool. Leaving `Skill` out of `tools` blocks
  skill invocation; the separate `skills:` field only preloads skill text.
- Background-task tools are `Monitor` and `TaskStop`. The docs do not list `MultiEdit`,
  `LS`, `BashOutput` or `KillShell`.
- An entry that names no tool: if no entry resolves, the subagent fails to launch. The docs
  do not say what happens when only some entries are unknown.
- `Bash(<pattern>)` inside `tools:` is not documented; command-level limits belong in
  `permissions.deny` in settings.
- The docs say nothing about token use as a function of the tool list.

## Goals / Non-Goals

**Goals:**

- `sj-review` cannot edit files: no Edit, Write or NotebookEdit.
- No agent can start subagents or call MCP tools, as none of their stages needs to.
- Each agent keeps every tool its body and the skills it follows rely on.

**Non-Goals:**

- Making `sj-review` fully read-only. It needs Bash for `sj verify <change>`,
  `sj next --brief review`, `git diff` and `git log`, and Bash can write files. The change
  removes the edit tools, so editing is no longer the easy path; a determined shell
  redirect is still possible. That residual is accepted and stated in the docs.
- Claims about start-up tokens. A shorter tool list may shrink a subagent's context, but
  this is unmeasured. A later change can measure it (for example, the first request's
  input tokens for `sj-review` with and without the line).
- Agent files for other adapters. Only the Claude Code adapter writes subagents; Codex,
  Gemini CLI, Cursor, Copilot and the rest are out of scope.
- Changing any agent body. The `sj-finish.md` body is being edited by the
  finish-asks-before-outward change; this change touches only generated frontmatter.

## Decisions

### Tool list per agent

| Agent | `tools:` | Why |
|---|---|---|
| `sj-tests` | `Read, Grep, Glob, Edit, Write, Bash, Skill, Monitor, TaskStop` | writes test files, runs `sj test`, commits |
| `sj-single` | same | writes tests and code, runs `sj test`, commits |
| `sj-implement` | same | writes code, runs `sj test --affected`, commits |
| `sj-finish` | same | `sj verify`, `sj spec archive`, git and `gh`, edits code to fix CI |
| `sj-review` | `Read, Grep, Glob, Bash, Skill, Monitor, TaskStop` | reads the diff and evidence, runs `sj verify`, `sj next --brief`, `git diff`; never edits |

- **Read, Grep, Glob** for every agent: reading the brief's files and the diff.
- **Bash** for every agent: `sj`, `git` and, for `sj-finish`, `gh`.
- **Skill** for every agent: `sj-review` follows the `sj-review` skill in plan and final
  mode, `sj-finish` follows `sj-verify` and `sj-finish` and points at `sj-debug`, and a writer
  may need `sj-debug` or `sj-verify`. Without `Skill` in an allowlist, none of that loads.
- **Monitor, TaskStop** for every agent: the bodies say to run a long command in the
  background and wait for it instead of `sleep`; these are the tools for watching and
  stopping a background run.
- **Edit, Write** only for the four writers.
- Left out everywhere:
  - `Agent` (and the old name `Task`): no agent body starts subagents; the writers' bodies
    forbid it. The `sj-review` skill's "Delegate" hint for a large diff no longer applies
    inside the `sj-review` agent, which reads the diff itself. The controller session still
    can delegate when it runs `sj-review` directly. Likewise, the `sj-finish` skill's hint to
    send mechanical CI fixes to the `sj-finish` subagent means, inside that subagent, doing
    the fix itself. The skill texts are left as they are; they hold in the main session.
  - `NotebookEdit`: the stages edit source and test files; a project whose tests live in
    notebooks can add it by hand.
  - `WebFetch`, `WebSearch`: the brief is complete and the agents read no web page.
  - MCP tools: no stage uses one.
  - Task-list and plan tools (`TaskCreate` and the rest, `TodoWrite`): the controller keeps
    the plan; Claude Code drops the interactive ones from subagents anyway.

Rejected: listing only what to deny with `disallowedTools: Edit, Write, NotebookEdit` on
`sj-review` and nothing elsewhere. It would leave every agent with MCP tools and `Agent`, and
a new edit tool in a later Claude Code would arrive enabled. An allowlist fails closed.

Rejected: `Bash(sj *), Bash(git *)` patterns in `tools:`. They are not documented for
`tools:`, and a pattern list that missed a command the brief needs would block the stage.

### Where the line goes

`tools:` comes right after `description:` and before `model:`, written as one
comma-separated line in the order of the table. `agent_source` gets the list from `AGENTS`,
which gains a fourth field per agent. A fixed order keeps the file byte-stable, so `sj update`
reports "up to date" on a second run.

Rejected: a YAML list. The other frontmatter fields are one line each, and the tests read
frontmatter line by line.

### No override in v1

The lists are fixed per agent; there is no `[models]` key or new section for them. A user who
needs a different list (an MCP server for a reviewer, `NotebookEdit` for a writer) edits the
agent file. `sj update` already keeps a hand-edited agent and says so with
`modified <path> (kept; sj update --force replaces it)`, and `--force` puts the generated file
back. That covers the rare case without a config key that every project would have to read
about.

Rejected: `tools = [...]` per stage in `[models]`. `[models]` is about models; a tools key
there would mix concerns, and it would apply to skills, which carry no `tools:` line. Rejected
for now: a new `[agents]` section. It can be added later without breaking anything if
hand-editing proves common.

### Existing projects

An agent file an older `sj` wrote carries a valid generated-file marker, so it counts as
unedited and the next `sj update` rewrites it with the line, printing
`updated .claude/agents/<name>.md`. Edited files are kept. Nothing else changes.

## Risks / Trade-offs

- [A tool name Claude Code does not know, e.g. `Monitor` on an older Claude Code] → the docs
  say a subagent fails to launch only when no entry resolves; the list always has `Read`.
  For a list with some unknown entries, the docs are silent, so the Claude Code 2.1.29 bundle
  was read (2026-12-18): its tool resolver puts names it does not know in `invalidTools` and
  gives the agent the ones it does know (`resolvedTools`). `invalidTools` is read only by the
  `/agents` editor, which shows them as "Unrecognized" and refuses to save such an agent from
  its own form; loading an agent file does not check it. So an unknown name is dropped and the
  agent still loads. A live run was not possible (the CLI on this machine was signed out).
- [A future stage step needs a tool not listed] → the agent reports `BLOCKED` or the call is
  refused; the fix is to add the tool to `AGENTS` and ship a release. Hand-editing is the
  stopgap.
- [`sj-review` can still write through Bash] → accepted; see Non-Goals. Settings-level
  `permissions.deny` rules are the project's choice, not specjutsu's.
- [Users relied on MCP tools inside these agents] → the CHANGELOG says MCP tools are no
  longer inherited and how to add them back by editing the agent file.
