## Context

The input is an outside design (not part of this repository): an orchestrator skill and a per-feature skill for another project, with
**[pluggable]** parts. This change keeps its shape and replaces those parts with specjutsu's own:

| Outside design | Here |
| --- | --- |
| per-feature skill (`/feature-dev`) | `feature-brief.md`, a brief that runs the existing chain; no second skill |
| explore / propose / clarify / apply [pluggable] | sj-explore → sj-propose → sj-clarify → sj-apply → sj-review → sj-finish |
| backlog table with IDs, phases, deps | the features, dependencies and expected files the user gives at start, kept in the batch record |
| `.dev/state.json` | `.specjutsu/orchestrate/<batch>.md` for what git cannot tell; `sj status --worktrees` (change `status-across-worktrees`) for task and scenario state |
| cost scripts, `prices.json`, orphan `costs` branch | `sj usage --json` by session and branch (built in the `sj-usage` session, branch `claude/sj-usage-39c985`); results go in the batch record |
| `merge: "agent"` / `"owner"` | the user's start words, per batch and session (below) |
| merge gate: green, clean final review, no exemption on scenario code | green checks and `sj-review` `APPROVED` on the head commit; `sj gate` in CI already checks red-before-green and exemptions |
| file-overlap check, ownership split in `background` | `Files:` lines compared by `sj status --worktrees`; expected files in the brief before `tasks.md` exists |
| `featureSessionModel` | the `[models]` stage of each skill and agent in the chain |
| identity script [pluggable] | the project's own rules (`CLAUDE.md`, hooks); the brief says to follow them |
| phases with owner-confirmed exit checks | batches: each batch is a fresh orchestrator session the user starts |
| retro (not in source) | change `add-orchestrate-retro` |

The skill needs Claude Code desktop session tools: start a session in a worktree, send a
message, list linked sessions, archive a session, bind a PR and set its monitor. No other agent
tool specjutsu supports has them.

The source's lessons, all kept:
- Starting a session is refused on a turn another session's message or an event started; offer
  cards instead (SKILL-072).
- `gh pr merge --delete-branch` fails while the branch is checked out in a worktree; delete the
  remote branch separately (SKILL-076).
- Auto-fix does not wake anyone when checks turn green; check waiting PRs at the next event,
  never poll (SKILL-076).
- Record cost before archiving, across every branch the feature used, subagents included
  (SKILL-077).
- Every event re-reads the whole orchestrator conversation; one session per batch (SKILL-078).
- Only the user starts it (SKILL-070).

## Goals / Non-Goals

**Goals:**
- Several features, each driven through the normal chain in its own session and worktree.
- Parallel where safe: dependencies, a limit, no overlapping files.
- The user stays the only source of a yes for outward actions, as `sj-finish` requires.
- Usage recorded and everything cleaned up per feature.

**Non-Goals:**
- Other agent tools.
- A backlog file in the repository, phases or exit checks. A batch is what the user names when
  starting it; a project that wants a backlog can keep one and name it in the start words.
- A PR size limit. specjutsu has no such rule today; a project can put one in `principles.md`,
  which `sj-review` checks.
- Turning on Remote Control. The user can do it; the skill does not change session settings.
- A cost ledger. `sj usage` reads transcripts on demand; the batch record keeps the figures.

## Decisions

- **Claude Code only, outside `SKILLS`.** The user chose this. A second list,
  `CLAUDE_SKILLS` with `CLAUDE_REFERENCES`, sits next to `SKILLS` in
  `crates/sj-adapters/src/claude.rs`. `skills_plan_with`, `skills_remove` and `has_skills` add
  it only for Claude's own copy (`.claude/skills/`, project and global); `shared_skills` keeps
  using `SKILLS` and `REFERENCES` alone. It stays out of `skills/COVERAGE.md`, which maps
  replaced workflows; the orchestrator replaces none. Rejected: shipping it everywhere with a
  "needs session tools" note.
- **One skill and a brief, not two skills.** The per-feature work is the existing chain. The
  source's feature skill could also run by hand; here that is just running the chain.
- **Questions go through the orchestrator (source §3.4).** A feature session sends every open
  decision as `QUESTION` and waits. The orchestrator answers only when the specs or docs settle
  it, quoting them, else asks the user and sends back the user's words quoted. The user then has
  one place to answer, and the quoted words are what later steps rely on. Rejected: each feature
  session asking the user, which scatters questions over many sessions.
- **The merge yes.** The user chose: their words when starting the batch are the yes for the
  actions they name, for that batch, in that session.
  - *Push and PR* happen in the feature session through `sj-finish`. Its brief quotes the
    user's words and names the actions they cover, the way `sj-finish` passes a yes to its
    subagent (SKILL-060 in PR #185).
  - *Merge* is done by the orchestrator, because it is the session the user spoke to, it orders
    the merges, and auto mode refuses `gh pr merge` inside a feature session (source §3.5).
  - Without merge words it asks before each merge. A new batch session asks again: the batch
    record is a record, never a yes.
  Rejected: a `merge = "agent"` setting, which is a yes from a file.
- **Merge gate.** Green checks, and the final `sj-review` verdict `APPROVED` on the PR's head
  commit; a behaviour fix after the review needs a re-review. Red-before-green and exemptions are
  `sj gate`'s job in CI, so a green check already covers them.
- **Cost through `sj usage`.** The `sj-usage` session builds the command with stable `--json`
  output and selection by branch and session. The orchestrator passes the feature session's id
  and every branch the `DONE` message names, so helper branches and subagents count. This
  change depends on it and defines no cost format of its own.
- **Batch record in `.specjutsu/orchestrate/<batch>.md`.** Untracked and never staged or
  committed (only `.specjutsu/ledger/` is ignored), in the main checkout, where the orchestrator runs. It holds what git and the
  ledgers cannot tell: features, dependencies, expected files, session ids, PRs, state, usage,
  and the user's to-dos.
- **Parallel limit 3 by default** (the source used 4 for a larger project), set by the user's
  words. No config key: it is a per-batch choice.
- **The `CLAUDE.md` block stays under 1,200 bytes.** Naming `sj-orchestrate` on the `Also:` line
  needed room, so two lines were shortened ("Start a one-scenario fix with `sj spec new --small`."
  and "`sj update` rewrites only this block; edit above or below it."). ADAPT-002 and ADAPT-086
  hold the limit; don't put the longer wording back. The `AGENTS.md` block keeps its wording.
- **No stage model.** `sj-orchestrate` belongs to no `[models]` stage, so it gets no `model:`
  line and runs on the session's model.

## Risks / Trade-offs

- [A feature session treats the quoted yes as "another agent's report", which SKILL-058
  rejects] → The brief is an instruction that quotes the user, as `sj-finish` does for its
  subagent. If PR #185's wording leaves doubt, `sj-finish` asks the user, which is safe. Flag for
  PR #185: say a session started for the user may act on the user's words quoted in its brief.
- [Desktop session tools change] → The skill names actions and gives each tool name once.
- [Merge order conflicts] → One merge at a time; the others merge `origin/main` next.
- [`sj usage` lands with different flags] → The skill names only `--json`, `--branch` and
  `--session`; task 3.6 checks them against the merged command.

## Principles

No deviation. "specjutsu never calls an LLM" holds: the skill runs in the user's agent; `sj`
only reads transcripts.
