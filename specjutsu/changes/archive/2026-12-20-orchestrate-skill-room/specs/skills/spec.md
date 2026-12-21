## ADDED Requirements

### Requirement: sj-orchestrate keeps its end steps in finish.md
The installed `sj-orchestrate` skill SHALL keep its "Feature done" and "End of the batch" steps in
the reference file `sj-orchestrate/finish.md`, which `sj init` and `sj update` install with its
other reference files. `SKILL.md` SHALL keep a section of each name that points to `finish.md`
without numbered steps of its own.

#### Scenario: SKILL-130 The end steps live in finish.md
- **WHEN** `sj init --agents claude` runs in an empty repository
- **THEN** `.claude/skills/sj-orchestrate/finish.md` exists with a "Feature done" and an "End of the batch" section, and `SKILL.md`'s sections of those names each name `finish.md` and have no numbered step, and `SKILL.md` no longer names `archive_session` or "fresh orchestrator session"

## MODIFIED Requirements

### Requirement: sj-orchestrate records usage before it archives and cleans up
For each merged feature, with `usage = true` in `[orchestrate]`, the installed `sj-orchestrate`
skill SHALL run `sj usage --json` with `--session` set to the feature session and `--branch` set
to every branch the feature used (the branches its `DONE` message names, `spec/<feature>` among
them), subagents included, and record the result in the batch record before archiving the
feature's session, as `usage.md` says. With `usage` false or absent it SHALL skip that step. It
SHALL then archive the session, and if `git worktree list` still shows the worktree, run
`git worktree remove` and `git worktree prune`, then delete the feature's branches locally and
remotely where they remain. These steps SHALL live in the reference file `sj-orchestrate/finish.md`.

#### Scenario: SKILL-077 Usage is recorded before the session is archived
- **WHEN** the installed `sj-orchestrate/finish.md` is read
- **THEN** under `usage = true`, `sj usage` with `--session` and a `--branch` for each branch the `DONE` message names appears before archiving the session, and archiving appears before `git worktree list`, `git worktree remove`, `git worktree prune` and the branch deletion

### Requirement: sj-orchestrate keeps a batch record and a fresh session per batch
The installed `sj-orchestrate` skill SHALL keep one batch record at
`.specjutsu/orchestrate/<batch>.md` with each feature's dependencies, expected files, session,
worktree, branch, PR, state and, with `usage = true`, recorded usage. At the end of a batch, with
`usage = true`, it SHALL record its own usage with `sj usage --session <its own session>` and
write the batch's totals, as `usage.md` says. It SHALL write the to-dos features reported for the
user, and tell the user to start a fresh orchestrator session for the next batch, since every
event re-reads the whole conversation and a long session grows costly. The end-of-batch steps
SHALL live in the reference file `sj-orchestrate/finish.md`.

#### Scenario: SKILL-078 The batch record and a fresh session per batch
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/finish.md` are read
- **THEN** `SKILL.md` names `.specjutsu/orchestrate/<batch>.md` with dependencies, expected files, session, worktree, branch, PR, state and usage (if on) per feature, and `finish.md` says to record its own usage with `sj usage --session` at the end of the batch only under `usage = true`, and to start a fresh orchestrator session for each batch

### Requirement: sj-orchestrate runs a retro before it records usage and archives
The installed `sj-orchestrate` skill SHALL name the `sj-retro` skill, and SHALL run it for each
merged feature's change after the merge and before `sj usage` is recorded and the session is
archived, in the "Feature done" steps of `sj-orchestrate/finish.md`. It SHALL no longer ship a
`retro.md` reference.

#### Scenario: SKILL-085 The retro comes between the merge and the usage record
- **WHEN** the installed `sj-orchestrate/finish.md` is read
- **THEN** it names `sj-retro`, the retro step appears after merging and before `sj usage` and archiving the session, and the `sj-orchestrate` folder has no `retro.md`

### Requirement: sj-orchestrate reserves each feature's scenario IDs before it starts
Before starting a feature, `sj-orchestrate` SHALL reserve scenario numbers for it with
`sj ids reserve <feature> <PREFIX> <n>` for each capability the feature is expected to touch, and
fill the reserved ranges into the brief. `feature-brief.md` SHALL tell the feature session to use
those IDs and to send a `QUESTION` before taking an ID outside them. In "Feature done", in
`sj-orchestrate/finish.md`, the orchestrator SHALL run `sj ids release <feature>`.

#### Scenario: SKILL-094 Reserved IDs go in the brief and are released when done
- **WHEN** the installed `sj-orchestrate/SKILL.md`, `sj-orchestrate/finish.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `SKILL.md` names `sj ids reserve` before `start_session`, `finish.md` names `sj ids release` in "Feature done", and `feature-brief.md` has a reserved-IDs line and says to send a `QUESTION` before using an ID outside it

### Requirement: sj-orchestrate records usage only when usage is on
At start `sj-orchestrate` SHALL read `[orchestrate]` from `specjutsu.toml` and run `sj doctor`,
stopping on a config error. With `usage` false or absent it SHALL run no `sj usage` and record no
usage in the batch record, for features or for itself. With `usage = true` it SHALL record usage
before archiving each feature and for itself at the end of the batch. The usage steps SHALL live
in the reference file `sj-orchestrate/usage.md`, which `SKILL.md` and `finish.md` name only under `usage = true`.

#### Scenario: SKILL-115 No usage is recorded unless usage is on
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says to read `[orchestrate]` and run `sj doctor` at start, and that with `usage` false or absent (the default) it runs no `sj usage` and records no usage, for a feature or at the end of the batch

#### Scenario: SKILL-116 With usage on, usage is recorded as before
- **WHEN** the installed `sj-orchestrate/SKILL.md`, `sj-orchestrate/finish.md` and `sj-orchestrate/usage.md` are read
- **THEN** `finish.md`'s "Feature done" and "End of the batch" steps name `usage.md` only under `usage = true`, still before `archive_session`, `SKILL.md`'s sections of those names name `usage.md`, if at all, only under `usage = true`, and `usage.md` runs `sj usage --json --session` for each feature and `sj usage --session` for the orchestrator
