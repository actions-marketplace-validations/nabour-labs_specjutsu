# Retro: add-sj-retro

Run with `sj-retro` after PR #217 merged (07cbe8e3). Every proposal got an answer; none is left
open.

## Applied (each on the user's yes)

1. Principle "pull requests": a change's PR carries its spec and implementation; no spec-only
   PRs. Evidence: the gate failed at 06e8bb54 with 13 problems on the spec-only PR.
2. Principle under "tests": skill-text tests assert each THEN clause's exact phrase. Evidence:
   task 1.5 review, CHANGES_REQUESTED on substring matches (`"pr"` inside "approved"); fixed
   in a23dfbed.
3. Project tasks template `specjutsu/templates/tasks.md`: a task that edits a shipped skill
   lists its `skills/`, `.claude/skills/` and `.agents/skills/` copies in `Files:`. Evidence:
   the plan review's blocking finding 1; `orchestrate-model` needed the same globs.
4. `[models]` `implement = claude-sonnet-5-5, medium`. Evidence: `sj usage add-sj-retro`,
   sj-implement 4.10M tokens over 107 calls on claude-opus-5-5, and no review finding against
   its code.

## Filed upstream (on the user's yes)

5. nabour-labs/specjutsu#219: the `sj-tests` brief should add a `Specjutsu-Allow:
   weakened-test` trailer when a modified scenario drops a THEN clause. Evidence: task 1.3
   review; fixed by the trailer in 91d7cb90.
6. nabour-labs/specjutsu#220: `sj-orchestrate/SKILL.md` is at 6,000 of 6,000 bytes. Evidence:
   task 2.1 DONE_WITH_CONCERNS; a 6,011-byte wording failed SKILL-070.

## Dropped

- The ubuntu CI failure on b51bf05f was a PowerShell crash on the runner, in install tests the
  change did not touch; no project setting covers it.
