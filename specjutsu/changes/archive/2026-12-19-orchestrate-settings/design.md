## Context

`sj-orchestrate` landed in change `add-sj-orchestrate`, merged and not yet archived. Its "Feature
done" step 3 and its "End of the batch" step run `sj usage` unconditionally (SKILL-077). The user
wants usage recording to be a setting, off by default.

## Goals / Non-Goals

**Goals:** usage off by default; one place for the orchestrator's settings; a token budget that can
only exist when usage is on.

**Non-Goals:** the parallel limit stays in the user's start words, as main's skill has it; moving it
into config is a separate decision.

## Decisions

- **`[orchestrate]`, not `[orchestrator]`.** It is named after the skill, like `[review]` after the
  review step.
- **The skill reads the table from `specjutsu.toml` and runs `sj doctor`.** `sj doctor` already
  reports config errors, so an invalid table stops the orchestrator with sj's own message, and sj
  stays the only judge of valid values. Rejected: a new `sj config` command, larger than this needs.
- **`token_budget` needs `usage = true`.** A budget cannot be kept without counting; refusing the
  combination beats a budget that silently does nothing.
- **ADDED for the new rules, MODIFIED for SKILL-077 and SKILL-078.** The usage-off and budget
  rules are new requirements. `add-sj-orchestrate` was archived while this change was open, so
  its usage requirements (SKILL-077, SKILL-078) are in `specs/` and said usage is always recorded;
  this change rewrites them as MODIFIED, conditional on `usage = true` and pointing to `usage.md`.
  Their tests gain the `usage = true` condition and fail on the base branch, where it is missing.
- **The usage steps and the budget live in `usage.md`.** The `sj-orchestrate` body reached its
  6,000-byte limit with the usage-off rule, and the budget rule needs about 150 bytes more. Usage
  is off by default, so the reference file `usage.md` carries text most batches never read, and
  `SKILL.md` names it only under `usage = true`. Rejected: moving an unrelated section (Messages,
  Merge gate) out, which puts a core part of the loop where the orchestrator may not look, and
  raising the body limit, which every skill is held to.

## Risks / Trade-offs

- [Two requirements described usage recording] → SKILL-077 and SKILL-078 are MODIFIED here, so
  `specs/` says one thing after the archive.
- [The skill body is at its 6,000-byte limit] → wording cut in task 2.1 to make room (the `BLOCKED`
  example "a purchase", the closing list of the Messages section, "step 1 confirmed the merge")
  repeats rules stated elsewhere in the skill; a later addition needs another move to a reference
  file.
