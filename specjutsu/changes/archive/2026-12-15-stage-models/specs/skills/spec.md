## ADDED Requirements

### Requirement: sj-apply splits test writing from implementing
The installed `sj-apply` skill SHALL ship a `test-writer-prompt.md` that has the subagent write
the failing tests, record red with `sj test <ID>` and commit `test(<ID>): red`, and that tells
it not to write implementation code. Its `implementer-prompt.md` SHALL have the subagent make
the red tests pass, commit `feat(<ID>): green`, and never edit the test files the test-writer
committed. `sj-apply` SHALL dispatch the `sj-tests`, `sj-implement` and `sj-review` subagents
by name where the agent tool has them, and a general subagent with the same prompt where it
does not.

#### Scenario: SKILL-034 The test-writer and the implementer are separate
- **WHEN** the installed `sj-apply` skill, `test-writer-prompt.md` and `implementer-prompt.md` are read
- **THEN** `sj-apply` names `test-writer-prompt.md`, `sj-tests`, `sj-implement` and `sj-review`; the test-writer prompt names `sj test <ID>` and `test(<ID>): red` and says not to write implementation code; and the implementer prompt names `feat(<ID>): green` and says never to edit the tests

### Requirement: sj-apply follows the project's review settings
The installed `sj-apply` skill SHALL read the `review:` line of `sj next` and SHALL: run a plan
review with `sj-review` in plan mode before the first task when it lists `plan`; send each task
to a fresh reviewer when it lists `per-task`; otherwise close a task on `sj verify` evidence
alone, except that a `(no-scenario: …)` task that edits source and a task reported
`DONE_WITH_CONCERNS` are always reviewed; run the final review when it lists `final`; and stop
the fix loop after the number of rounds it gives.

#### Scenario: SKILL-035 sj-apply reads the review line
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names the `review:` line, `plan`, `per-task`, `final` and `rounds`, and says a `DONE_WITH_CONCERNS` task is always reviewed

### Requirement: sj-review has a plan mode
The installed `sj-review` skill SHALL have a plan mode that, before any code exists, checks the
change's scenarios, that every requirement has a scenario and every scenario a task, and the
order of the tasks, and answers `APPROVED` or `CHANGES_REQUESTED`.

#### Scenario: SKILL-036 sj-review reviews a plan
- **WHEN** the installed `sj-review` skill is read
- **THEN** it has a `## Plan mode` section that names scenarios, task order, `APPROVED` and `CHANGES_REQUESTED`
