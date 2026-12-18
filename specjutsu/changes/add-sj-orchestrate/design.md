## Context

The input was an outside design for another project: an orchestrator skill plus a per-feature
skill, with pluggable parts for the spec workflow, the status store, the cost source and the
merge policy. This change keeps its shape and replaces those parts with specjutsu's own:

| Outside design | Here |
| --- | --- |
| per-feature skill | `feature-brief.md`, a brief that runs the existing chain; no second skill |
| pluggable spec workflow | sj-explore → sj-propose → sj-clarify → sj-apply → sj-review → sj-finish |
| pluggable status store | `sj status --worktrees` (change `status-across-worktrees`) plus the batch record |
| pluggable cost source | `sj usage --branch` (change `add-sj-usage`) |
| `merge: "agent"` config | the user's start words, quoted in briefs; the orchestrator merges (below) |
| file-overlap check | each change's `Files:` lines, compared by `sj status --worktrees` |
| retro before archive | change `add-orchestrate-retro` |

The skill uses Claude Code desktop session tools: start a session (with a worktree), send it a
message, list linked sessions, archive a session, and the PR monitor. No other agent tool that
specjutsu supports has them.

The outside design's lessons, all kept:
- Starting a session is refused on a turn that another session's message started; offer a card
  instead (SKILL-072).
- `gh pr merge --delete-branch` fails while the branch is checked out in a worktree (SKILL-076).
- Auto-fix does not wake anyone when checks turn green (SKILL-076).
- Record cost before archiving, so the figures are in the batch record before the session
  leaves the sidebar and its worktree and branch are gone (SKILL-077).
- Start a fresh orchestrator session per batch, since a long one gets costly (SKILL-078).
- Only the user starts it (SKILL-070).

## Goals / Non-Goals

**Goals:**
- Several features, each driven through the normal chain in its own session and worktree.
- Parallel where safe: dependencies, a limit, no overlapping files.
- The user stays the only source of a yes for outward actions, as `sj-finish` requires.
- Usage recorded and everything cleaned up per feature.

**Non-Goals:**
- Other agent tools. Codex, Gemini CLI and the rest get nothing; see Decisions.
- A scheduler or a daemon. The orchestrator acts when a feature session reports or the user
  writes, and never polls.
- Deciding the features. The user names them; the orchestrator may run `sj-explore` in each
  feature session, not decide what to build.

## Decisions

- **Claude Code only, outside `SKILLS`.** The user chose this. A second list,
  `CLAUDE_SKILLS` with `CLAUDE_REFERENCES`, sits next to `SKILLS` in
  `crates/sj-adapters/src/claude.rs`. `skills_plan_with`, `skills_remove` and `has_skills` add
  it only for Claude's own copy (`.claude/skills/`, project and global); `shared_skills` keeps
  using `SKILLS` and `REFERENCES` alone. It stays out of `skills/COVERAGE.md`, which maps
  replaced workflows; the orchestrator replaces none. Rejected: shipping it everywhere with a
  "needs session tools" note, which gives other tools a skill they can never run.
- **One skill and a brief, not two skills.** The per-feature work is the existing chain, so the
  feature session needs a brief that names it, not a new skill to keep in step with six others.
- **The merge yes.** The user chose: their own words when starting the batch are the yes for
  the actions they name, for that batch, in that session. Split by who acts:
  - *Push and PR* happen in the feature session through `sj-finish`. Its brief quotes the
    user's words verbatim and names the actions they cover, the way `sj-finish` passes a yes
    to its subagent (SKILL-060 in PR #185).
  - *Merge* is done by the orchestrator itself, because it is the session the user spoke to and
    it has to sequence merges anyway (one at a time, others then merge `origin/main`).
  - Without merge words it asks before each merge. A new batch session asks again: the batch
    record is a record, never a yes.
  Rejected: a `merge = "agent"` setting, which would be a yes from a file; asking per feature
  always, which defeats running unattended; never merging, which the user did not pick.
- **Batch record in `.specjutsu/orchestrate/<batch>.md`.** Untracked (`.specjutsu/` is
  ignored), in the checkout the orchestrator runs in. It holds what git and the ledgers cannot
  tell: the features, dependencies, expected files, session ids, PRs, state and recorded usage.
  Each worktree's own ledger stays the source of truth for task and scenario state, read with
  `sj status --worktrees`.
- **Expected files before `tasks.md` exists.** Before a feature is proposed, the orchestrator
  asks the user or reads the feature's description for the areas it will touch and records them
  as globs. Once the feature has `tasks.md`, its `Files:` lines replace them and
  `sj status --worktrees` checks overlap mechanically before `sj-apply`.
- **Parallel limit 3 by default**, set by the user's words ("two at a time"). No config key: it
  is a per-batch choice, and a key would add a CONF scenario for little gain.
- **No stage model.** `sj-orchestrate` belongs to no `[models]` stage, so it gets no `model:`
  line and runs on the session's model. Feature sessions run the chain, whose skills and agents
  carry their own stage models.
- **Remote branch deletion.** After a merge it deletes the remote branch only when the merge
  did not (the repository's auto-delete setting). That deletion is part of the merge the user
  said yes to; with no merge yes, it is asked together with the merge.

## Risks / Trade-offs

- [The feature session treats a quoted yes from the orchestrator as "another agent's report",
  which SKILL-058 rejects] → The brief is an instruction that quotes the user's words, as
  `sj-finish` does for its subagent. If PR #185's wording leaves doubt, the feature session's
  `sj-finish` asks the user, which is safe. Flag for PR #185: say a session started for the
  user may act on the user's words quoted in its brief.
- [Desktop session tools change name or behaviour] → The skill names actions ("start a
  session in a worktree") and gives the tool names once, so a rename touches one line.
- [Merge order conflicts] → One merge at a time, then every other in-flight feature merges
  `origin/main` before its next push.
- [Cost of the orchestrator itself] → A fresh session per batch; feature sessions are counted by
  `sj usage` per branch, while the orchestrator's own session is on the default branch and is
  reported with `--session`.

## Principles

No deviation. "specjutsu never calls an LLM" holds: the skill runs in the user's agent; `sj`
only reads transcripts (`add-sj-usage`).
