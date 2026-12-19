## Context

`sj gain` measures bytes of command output saved; nothing measures the tokens a change actually
cost. Claude Code already records every API call's usage in its session transcripts, JSON Lines
files under `~/.claude/projects/<encoded working directory>/`:

- `<session>.jsonl` is the main conversation. Each assistant line carries `sessionId`, `cwd`,
  `gitBranch`, `timestamp` and `message` with `id`, `model` and `usage`
  (`input_tokens`, `output_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens`).
  One message is written on one line per content block, each with the same id and usage.
- `<session>/subagents/agent-<id>.jsonl` holds one subagent's conversation, with its own lines in
  the same shape, and `agent-<id>.meta.json` holds `agentType` and the dispatch `description`.
  A subagent's messages are not repeated in the main file.
- A worktree is its own working directory, so it gets its own project folder; Claude Code's
  `.claude/worktrees/<name>` worktrees sit inside the repository root.
- The folder name is the working directory with every character other than an ASCII letter or digit
  replaced by `-` (`/Users/a.b/app` → `-Users-a-b-app`), on every platform.

This was checked against the transcripts on the author's machine in December 2026. The format is
undocumented and can change.

## Goals / Non-Goals

**Goals:**

- One command that answers "what did this change cost, and where": per stage, model and task.
- A stable `--json` record the orchestrator skill can store when it archives a feature's session,
  selectable by branch and by session id.
- Read only; private by construction: only this repository's folders, never message text.

**Non-Goals:**

- Dollar cost. Prices change; a built-in table goes stale. A later change may add a user-kept prices
  file (`--prices <file>`), never a built-in table.
- Other agents (Codex, Cursor, Copilot, …). The reader sits behind a `Source` trait so one can be
  added per agent without touching selection or totals.
- Live tracking or writing anything to the ledger.

## Decisions

- **Records, then selection, then totals.** A `Source` yields `Call` records (session, branch, time,
  model, message id, four token counts, stage, task) plus the branches each change was worked on.
  Selection and summing are pure functions over records, so most rules are testable without files.
  Rejected: summing while reading, which would tie every rule to the Claude Code format.
- **Dedupe by message id across all files.** Content-block lines and forked sessions repeat a
  message; the first line seen with an id counts. A line without an id counts by itself.
- **Per-message branch.** Each message counts toward the `gitBranch` on its own line, so a session
  that switches branches splits correctly. Rejected: a session's first branch (decided in sj-clarify).
- **Change → branches from the transcripts.** A branch belongs to change `c` when a line on it ran a
  Bash command with a step (split on `;`, `&&`, `||`, `|` and newlines) whose first word is `sj`
  (or a path ending in `/sj`, `sj.exe`) and whose later words include `c` (`sj next c`,
  `sj task done c 1.1`, `sj spec new c`), or when a subagent on it got a brief naming `c, task N`.
  This works after the branch is deleted, which git refs would miss. `sj usage` steps don't count:
  the orchestrator runs `sj usage <change>` from its own branch, which would otherwise claim that
  branch. A word `sj` elsewhere (`cargo build --bin sj`) doesn't count either. Known limits: a step
  that starts with an environment assignment or a wrapper (`FOO=1 sj next c`, `rtk sj next c`) ties
  no branch, and `sj --json usage c` (a flag before the subcommand) is not recognised as `sj usage`;
  agents run the plain form, and the brief path still ties sj-apply subagents. The default branch
  (`origin/HEAD`'s target), `main`, `master` and `HEAD` are left out, because changes are often
  scaffolded or checked there; pass `--branch main` to include it. The unknown-change error applies
  only when neither `--branch` nor `--session` was given; with either, the selection is used as it
  is. Rejected: git refs (miss deleted branches); `--branch` only (decided in sj-clarify).
- **Sessions OR branches, then `--since`.** A message counts when its branch is in the branch set
  (from the change and `--branch`, or the current branch when none of change, `--branch` and
  `--session` is given) or its session is in the `--session` set; `--since` then narrows. The
  orchestrator skill calls `sj usage --json --session <feature session> --branch <b1> --branch <b2>`:
  its own conversation, on whatever branch, plus every worktree branch it dispatched to. Rejected:
  AND, which would drop the worktree sessions. A subagent's messages belong to the session whose
  folder holds it.
- **No branch to default to.** With no change, `--branch` or `--session`, a detached HEAD is an error
  (`HEAD is not on a branch: pass --branch or --session`) and so is a root outside a git repository
  (`<root> is not in a git repository: pass --branch or --session`), both exit 1. Rejected: counting
  every branch, which would report a whole repository's history as one change.
- **Stage = agent type.** `main` for the main conversation, the meta file's `agentType` for a
  subagent (`subagent` when the meta file is missing). Order: `main`, `sj-tests`, `sj-implement`,
  `sj-single`, `sj-review`, `sj-finish`, then the rest alphabetically.
- **Models sort by name.** The model table lists models alphabetically, a stable order for diffs; a call with no model shows as `-`, last.
- **Task, best effort.** For a subagent, the first `<change>, task <N>` in its first prompt; every
  `sj next --brief` prompt has this phrase, so sj-apply work is attributed exactly. Otherwise
  `task <N>` in the dispatch description (sj-apply's descriptions follow "Red tests for task 2.1",
  which is a convention, not a guarantee). Otherwise, and for the main conversation, `-`. The main
  conversation's own tokens are not split across tasks: that would need ledger timestamps and is
  guesswork for a conversation that interleaves tasks. Tasks sort numerically, `-` last.
- **Which folders.** Candidates are the folders whose name equals, or starts with followed by `-`,
  the encoded path of the repository root or of a worktree `git worktree list` reports. A candidate
  is kept only when the first `cwd` its transcripts record is the repository root, a worktree, or a
  path inside one. The `cwd` check rejects a sibling such as `app-bench` that shares the prefix. A
  removed worktree outside the repository root is no longer listed, so its folder is missed; Claude
  Code's own worktrees live inside the root and are kept.
- **Defensive parsing.** A line that is not JSON, or an assistant line whose usage fields are not
  non-negative integers, is skipped and counted (`skipped N unreadable transcript lines`, `line` for 1, as `sj gain` words it). Lines of
  other types are ignored, not skipped. Missing usage fields are 0.
- **Text output.** A header `usage <selection>`, then the stage, model and task tables, each with
  columns `calls input output cache-write cache-read total` and a `total` row. Plain integers, as
  `sj gain` prints.
- **JSON v1.** `{v, change, branches, sessions, since, total, stages, models, tasks, skipped}`;
  fields are only ever added. `sessions` lists ids so the orchestrator can tell what it recorded.
- **Exit codes.** 0 for a report or nothing selected; 1 for an unknown change or a git error.

## Risks / Trade-offs

- [The transcript format changes] → unknown lines are ignored, bad ones counted; the format notes
  above say where to look. A missing projects folder is "nothing selected", not an error.
- [Change → branch picks up an unrelated branch that ran `sj next c`] → the header lists the
  branches used, and `--branch` gives exact control.
- [Task attribution misses work outside sj-apply briefs] → it shows as `-`, never as a wrong task.
- [Large transcript folders are slow] → only this repository's folders are read, line by line.
