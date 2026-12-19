## ADDED Requirements

### Requirement: sj-orchestrate records usage only when usage is on
At start `sj-orchestrate` SHALL read `[orchestrate]` from `specjutsu.toml` and run `sj doctor`,
stopping on a config error. With `usage` false or absent it SHALL run no `sj usage` and record no
usage in the batch record, for features or for itself. With `usage = true` it SHALL record usage
before archiving each feature and for itself at the end of the batch.

#### Scenario: SKILL-090 No usage is recorded unless usage is on
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says to read `[orchestrate]` and run `sj doctor` at start, and that with `usage` false or absent (the default) it runs no `sj usage` and records no usage, for a feature or at the end of the batch

#### Scenario: SKILL-091 With usage on, usage is recorded as before
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its "Feature done" and "End of the batch" steps run `sj usage` only under `usage = true`, still before `archive_session`

### Requirement: sj-orchestrate holds a feature over its token budget
With `usage = true` and a `token_budget`, each time it wakes the orchestrator SHALL read each running
feature's tokens with `sj usage --json --session <feature session>`, hold a feature whose total
passes the budget, and ask the user whether to let it go on.

#### Scenario: SKILL-092 A feature over budget is held
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it names `token_budget`, `sj usage --json --session`, says to hold a feature over the budget and ask the user, and says this applies only with `usage = true`
