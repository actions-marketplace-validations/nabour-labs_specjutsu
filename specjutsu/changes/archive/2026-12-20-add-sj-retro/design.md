## Context

`add-orchestrate-retro` (archived 2026-12-19) gave `sj-orchestrate` a retro: the reference
`sj-orchestrate/retro.md` reads a merged feature's evidence (ledger, review rounds, subagent
statuses, clarify questions, batch-record messages), turns each finding into one proposal with
its evidence, sends proposals only to project-owned settings, writes lessons about specjutsu as
issue-ready reports, and applies each proposal only on its own yes (SKILL-085..089).

`sj-orchestrate` is Claude-only (`CLAUDE_SKILLS`) and the user starts it for a batch. Most
changes finish with `sj-finish` alone, and Codex, Cursor and the other agents never see the
orchestrator, so they get no retro.

`sj usage [<change>] [--branch B]... [--session ID]... [--since T] [--json]` is on main. It reads
Claude Code transcripts only.

In a batch, `sj usage` runs only when `[orchestrate]` has `usage = true` (off by default).

Budgets: `sj-finish` body 5,571 / 6,000 bytes; `sj-orchestrate` body 5,967 / 6,000; the
CLAUDE.md block 1,198 / 1,200.

## Goals / Non-Goals

**Goals:**

- One retro, available to every agent, after any finished change.
- The orchestrator keeps its retro by calling the same skill, with no copy of the rules.
- Proposals for `[models]` rest on real token numbers from `sj usage`.

**Non-Goals:**

- Editing generated skills or agents, or "passing" `docs/skill-evals.md` automatically.
- A new CLI command. `sj ledger --json`, `git log --grep 'fix('`, `gh pr view --comments` and
  `sj usage --json` already give the evidence deterministically.
- Filing issues upstream without the user's yes.
- Naming `sj-retro` in the CLAUDE.md or AGENTS.md block.

## Decisions

1. **Extract the orchestrator's retro into a shared `sj-retro` skill.** Its rules move from
   `sj-orchestrate/retro.md` into `sj-retro/SKILL.md`, and SKILL-086..089 are modified to read
   that file instead. The orchestrator's step becomes "run `sj-retro` for the feature's change".
   - Rejected: extending `retro.md` only. It stays Claude-only and batch-only.
   - Rejected: a retro section in `sj-finish`. It has 429 bytes left, too few for the rules, and the
     retro would then run only through `sj-finish`.
   - Rejected: a shared reference file that both skills load. The skill check requires a
     `SKILL.md` to name only references in its own folder, and a reference is not invocable on
     its own ("let's do a retro").
   - Rejected: `sj retro <change>` printing the evidence. It duplicates `sj ledger`, `git log` and
     `sj usage`, and roughly doubles the scenarios. It can come later if agents miss evidence.

2. **The batch-specific parts live in `sj-retro`, phrased without the orchestrator's name.**
   "When it runs for a feature with a batch record" keeps the orchestrator's edit to one line
   (its body is near the limit) and keeps the shared copy from naming `sj-orchestrate`, which
   ADAPT-116 forbids outside `.claude/`.

3. **`sj-finish` gets one sentence** in "After the PR merges": offer `sj-retro` before removing
   the worktree. The worktree holds the ledger (`.specjutsu/`), so the order matters.

4. **`retro.md` goes away** from `CLAUDE_REFERENCES`. ADAPT-047 already removes a reference no
   longer shipped (an unedited copy is removed, an edited one kept), so no new adapter
   behaviour is needed; SKILL-085 checks the folder has no `retro.md`.

5. **The CLAUDE.md block is left alone.** It has 2 bytes free. `sj-finish` and `sj-orchestrate` lead the agent to `sj-retro`, and its
   description triggers on "retro" / "what went wrong". A later change can trim the block to fit it.

6. **The retro runs after the merge.** It then sees the PR's review comments and CI-fix rounds,
   and matches the orchestrator's order.
   - Rejected: before the PR opens. Approved changes would ride in the same PR, but the retro
     would miss what reviewers found.

7. **Open items go to a committed `retro.md` in the archived change folder**, in the follow-up PR
   with the approved changes. It is unrelated to the `sj-orchestrate/retro.md` reference that
   decision 4 removes.
   - Rejected: a git-ignored `.specjutsu/retro/<change>.md`. It goes when the worktree is removed.
   - Rejected: the chat only. Unanswered items are lost with the session.
   - The skill always writes the full path `<spec_root>/changes/archive/<date>-<change>/retro.md`:
     the skill check reads a bare `retro.md` as a missing reference (`named_references`).

9. **In a batch the retro reads the feature's ledger with `sj ledger --root <feature worktree>`**,
   read only, since the orchestrator works from the main checkout and never edits a feature's
   worktree (SKILL-081). The worktree is removed only after the retro.

10. **Unchanged scenarios in modified requirements** (SKILL-001, ADAPT-115, ADAPT-117, ADAPT-118)
    are copied word for word, so they need only a passing test, not a new red.

8. **`sj-retro` takes the `review` stage's model**, as it judges finished work.
   - Rejected: `explore`, `finish` (cheap model, weaker judgment) and no stage.

## Risks / Trade-offs

- [Eleven skills changes counts in tests and docs] -> tasks list every place ("ten skills" in
  README, site pages, `SKILLS` arrays, ADAPT-116).
- [After-merge retro needs a second PR for approved changes] -> one small PR per retro, and
  none when nothing was approved and nothing is left to record (SKILL-112).
- [`sj usage` is Claude Code only, and off in a batch by default] -> the skill says to go on
  without it (SKILL-110) and to respect `usage = true` (SKILL-114).
- [A user may have hand-edited `retro.md`] -> `sj update` keeps an edited copy and says so
  (ADAPT-047); the CHANGELOG notes the move.
- [`sj-orchestrate` has 33 bytes left] -> its step swaps `retro.md` for `sj-retro`; everything
  batch-specific lives in `sj-retro` (decision 2).
