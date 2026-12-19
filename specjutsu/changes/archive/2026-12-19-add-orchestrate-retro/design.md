## Context

`sj-orchestrate` (change `add-sj-orchestrate`) merges a feature, records `sj usage`, archives
the session and removes the worktree (SKILL-077). The evidence of how the feature went is in
the feature's ledger, its commits, and its session's reports, and is easiest to reach before
the worktree goes. The user wants a retro there, with improvements proposed and applied only on
their yes.

`sj update` regenerates the skills and agents under `.claude/` and `.agents/`, and keeps a
hand-edited one frozen unless `--force`. `docs/skill-evals.md` holds manual pressure tests for
specjutsu's own skills; it is not an automatic gate.

## Goals / Non-Goals

**Goals:**
- One retro per merged feature, before archiving, from evidence already on disk.
- Proposals the user can accept one by one, aimed where they last.

**Non-Goals:**
- Editing generated skills or agents, in the project or upstream.
- A retro across a whole batch. The batch record collects the per-feature retros; a summary
  across them can come later.
- New CLI commands. The retro uses `sj ledger`, `git log` and the session's reports.

## Decisions

- **A reference file, not a new skill.** The retro runs only inside the orchestrator, at one
  point. A file next to `SKILL.md` keeps the skill under its 6,000-byte body limit. Rejected: an
  `sj-retro` skill, which would need its own install rules and a place in the chain.
- **Its own change, after `add-sj-orchestrate`.** The user chose four changes. The
  orchestrator works without a retro; adding it later changes one step and one reference.
- **Between merge and usage record.** After the merge the evidence is final; before archiving,
  the feature session can still be asked a question. Usage comes after it because the retro may
  ask the feature session a question, which spends tokens on that branch. Rejected: after archiving, when the session is harder to
  reach.
- **Targets: principles, `[models]`, `[review]`, templates.** These are the levers a project
  owns and that `sj update` never touches. Examples: a principle the reviewer kept enforcing by
  hand, a stage model raised after repeated `max_rounds`, `[review] plan = true` after a
  rewritten plan, a template line for a section the proposals kept missing.
- **specjutsu's own skills: an issue-ready report.** In this repository, or in any project, a
  lesson about `sj-apply` and the rest belongs upstream. Filing an issue is outward, so it waits
  for a yes, the same as a push. In specjutsu's own repository the report may also suggest a
  pressure test for `docs/skill-evals.md`; adding one is a normal change, not part of the retro.
- **Unanswered proposals do not block archiving.** A batch may run while the user is away; the
  proposals stay in the batch record for later.

## Risks / Trade-offs

- [Retros produce noise] → One proposal per finding, each citing its evidence; a feature with
  no red reruns, no extra review rounds and no blockers gets "no proposals".
- [Retro tokens add cost] → It reads `sj ledger` and `git log` output, not transcripts, and runs
  on the orchestrator's model.
