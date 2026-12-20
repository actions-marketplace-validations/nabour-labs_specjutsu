## ADDED Requirements

### Requirement: sj-orchestrate records usage only when usage is on
At start `sj-orchestrate` SHALL read `[orchestrate]` from `specjutsu.toml` and run `sj doctor`,
stopping on a config error. With `usage` false or absent it SHALL run no `sj usage` and record no
usage in the batch record, for features or for itself. With `usage = true` it SHALL record usage
before archiving each feature and for itself at the end of the batch. The usage steps SHALL live
in the reference file `sj-orchestrate/usage.md`, which `SKILL.md` names only under `usage = true`.

#### Scenario: SKILL-115 No usage is recorded unless usage is on
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says to read `[orchestrate]` and run `sj doctor` at start, and that with `usage` false or absent (the default) it runs no `sj usage` and records no usage, for a feature or at the end of the batch

#### Scenario: SKILL-116 With usage on, usage is recorded as before
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/usage.md` are read
- **THEN** `SKILL.md`'s "Feature done" and "End of the batch" steps name `usage.md` only under `usage = true`, still before `archive_session`, and `usage.md` runs `sj usage --json --session` for each feature and `sj usage --session` for the orchestrator

### Requirement: sj-orchestrate holds a feature over its token budget
With `usage = true` and a `token_budget`, each time it wakes the orchestrator SHALL read each running
feature's tokens with `sj usage --json --session <feature session>`, hold a feature whose total
passes the budget, and ask the user whether to let it go on. This rule SHALL live in `usage.md`, and
`SKILL.md`'s start step SHALL tell it to read `usage.md` under `usage = true`.

#### Scenario: SKILL-117 A feature over budget is held
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/usage.md` are read
- **THEN** `SKILL.md`'s start step says, under `usage = true`, to read `usage.md` and follow it each time it wakes, and `usage.md` names `token_budget`, `sj usage --json --session`, says to hold a feature over the budget and ask the user, and says this applies only with `usage = true`

## MODIFIED Requirements

### Requirement: sj-orchestrate records usage before it archives and cleans up
For each merged feature, with `usage = true` in `[orchestrate]`, the installed `sj-orchestrate`
skill SHALL run `sj usage --json` with `--session` set to the feature session and `--branch` set
to every branch the feature used (the branches its `DONE` message names, `spec/<feature>` among
them), subagents included, and record the result in the batch record before archiving the
feature's session, as `usage.md` says. With `usage` false or absent it SHALL skip that step. It
SHALL then archive the session, and if `git worktree list` still shows the worktree, run
`git worktree remove` and `git worktree prune`, then delete the feature's branches locally and
remotely where they remain.

#### Scenario: SKILL-077 Usage is recorded before the session is archived
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** under `usage = true`, `sj usage` with `--session` and a `--branch` for each branch the `DONE` message names appears before archiving the session, and archiving appears before `git worktree list`, `git worktree remove`, `git worktree prune` and the branch deletion

### Requirement: sj-orchestrate keeps a batch record and a fresh session per batch
The installed `sj-orchestrate` skill SHALL keep one batch record at
`.specjutsu/orchestrate/<batch>.md` with each feature's dependencies, expected files, session,
worktree, branch, PR, state and, with `usage = true`, recorded usage. At the end of a batch, with
`usage = true`, it SHALL record its own usage with `sj usage --session <its own session>` and
write the batch's totals, as `usage.md` says. It SHALL write the to-dos features reported for the
user, and tell the user to start a fresh orchestrator session for the next batch, since every
event re-reads the whole conversation and a long session grows costly.

#### Scenario: SKILL-078 The batch record and a fresh session per batch
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it names `.specjutsu/orchestrate/<batch>.md` with dependencies, expected files, session, worktree, branch, PR, state and usage (if on) per feature, says to record its own usage with `sj usage --session` at the end of the batch only under `usage = true`, and says to start a fresh orchestrator session for each batch
