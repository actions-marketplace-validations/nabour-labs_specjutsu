## Why

A finished change leaves evidence of what went wrong: scenarios that went red more than once,
tasks that went round review until `max_rounds`, subagents that came back `BLOCKED`, questions
`sj-clarify` had to ask, stages that spent most of the tokens. Today only the orchestrator turns
that evidence into lasting improvements, through its retro (`sj-orchestrate/retro.md`,
SKILL-085..089). That retro is Claude Code only and runs only inside an orchestrated batch, so a
change finished the usual way with `sj-finish`, or with any other agent, gets no retro and the
same mistakes repeat.

The retro must change only what the project owns. Editing the generated skills would stop
`sj update` from fixing them (it keeps a hand-edited copy unless `--force`), and the manual
pressure tests in `docs/skill-evals.md` can't be "passed" automatically. So proposals go to
`principles.md`, `[models]`, `[review]` and templates, each on the user's yes, and a lesson about
specjutsu itself becomes a report the user can file upstream.

## What Changes

- New shared skill `sj-retro`, installed by every adapter that installs the `sj-*` skills. It
  holds the retro rules that today live in `sj-orchestrate/retro.md`, plus inputs that exist
  outside a batch: `sj usage <change> --json` (per stage and model) and the PR's review comments.
- `sj-finish` offers `sj-retro` after the PR merges, before the worktree (and its ledger) is
  removed.
- `sj-orchestrate` runs `sj-retro` for each merged feature, adding the batch record's
  `QUESTION`, `BLOCKED` and `note:` messages as evidence and writing proposals and reports to
  the batch record. **BREAKING** for anyone reading the file directly: `sj-orchestrate/retro.md`
  is no longer shipped; `sj update` removes an unedited copy (ADAPT-047).
- The skill set grows from ten to eleven `sj-*` skills.
- Docs: README, site pages, `docs/skill-evals.md` and CHANGELOG.

No new CLI command: the evidence comes from `sj ledger`, `git log`, `gh` and `sj usage`, which
already exist. specjutsu still never calls an LLM; the retro is a skill the agent runs.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: the skill set, the new `sj-retro` skill, `sj-finish`'s offer, and the orchestrator's
  retro step (SKILL-085..089 now point at `sj-retro`).
- `adapters`: the shared `.agents/skills/` copy holds eleven skills.

## Impact

- `crates/sj-adapters/assets/skills/sj-retro/SKILL.md` (new), `skills/sj-retro/SKILL.md`.
- `crates/sj-adapters/src/claude.rs` (`SKILLS`, `CLAUDE_REFERENCES`), `crates/sj-adapters/src/skills.rs`
  (`SKILLS`), `stages.rs` (`review` stage).
- `sj-orchestrate/SKILL.md` and `sj-finish/SKILL.md` (one line each; `sj-finish` is at
  5,571 of 6,000 bytes, `sj-orchestrate` at 5,967).
- Tests in `crates/sj-adapters/tests/` that count ten skills.
- Not touched: the CLAUDE.md and AGENTS.md blocks (the CLAUDE.md block is at 1,198 of 1,200
  bytes).

## Clarifications

- Extend the orchestrator's retro, or make it standalone? → a standalone shared `sj-retro` skill that the orchestrator calls, with no new CLI command.
- When does the retro run? → after the PR merges, before the worktree is removed.
- Where do unanswered proposals and reports go outside a batch? → a committed `retro.md` in the archived change folder, in a follow-up PR.
- Which `[models]` stage carries the skill? → `review`.
