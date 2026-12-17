## ADDED Requirements

### Requirement: sj-apply follows the pairing line
The installed `sj-apply` skill SHALL read the `pairing:` line of `sj next`. On `split` it SHALL
dispatch `sj-tests` then `sj-implement`. On `single` it SHALL dispatch `sj-single` once with
`sj next --brief single`, SHALL review the task even when `review:` does not list `per-task`,
and SHALL send review findings to `sj-tests` or `sj-implement` as for a split task.

#### Scenario: SKILL-049 sj-apply dispatches by pairing
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names `pairing:`, `split`, `single`, `sj-single` and `sj next --brief single`, and lists a `single` task among the tasks that are reviewed without `per-task`

### Requirement: The single prompt keeps red before green
The installed `sj-apply/single-prompt.md` SHALL tell the subagent to write the failing test,
record red with `sj test <ID>` and commit `test(<ID>): red` before it writes any
implementation code, to commit `feat(<ID>): green` separately, not to edit the tests after the
red commit, and never to run `sj task done`.

#### Scenario: SKILL-050 The single prompt orders test, red commit, code
- **WHEN** the installed `sj-apply/single-prompt.md` is read
- **THEN** `test(<ID>): red` appears before `feat(<ID>): green`, and it names `sj test <ID>`, says not to edit the tests after the red commit, names the statuses `DONE`, `DONE_WITH_CONCERNS`, `NEEDS_CONTEXT` and `BLOCKED`, and says never to run `sj task done`

### Requirement: The task reviewer checks that green left the tests alone
The installed `sj-apply/task-reviewer-prompt.md` SHALL tell the reviewer that a `feat` commit
which changes, weakens or deletes a test from the task's `red` commit is a blocking finding.

#### Scenario: SKILL-051 An edited test in the green commit is blocking
- **WHEN** the installed `sj-apply/task-reviewer-prompt.md` is read
- **THEN** it names the `feat` commit and the `red` commit's tests, and calls a change to those tests in the `feat` commit a blocking finding

## MODIFIED Requirements

### Requirement: sj-apply follows the project's review settings
The installed `sj-apply` skill SHALL read the `review:` line of `sj next` and SHALL: run a plan
review with `sj-review` in plan mode before the first task when it lists `plan`; send each task
to a fresh reviewer when it lists `per-task`; otherwise close a task on `sj verify` evidence
alone, except that a `(no-scenario: …)` task that edits source, a task whose `pairing:` is
`single` and a task reported `DONE_WITH_CONCERNS` are always reviewed; run the final review when
it lists `final`; and stop the fix loop after the number of rounds it gives.

#### Scenario: SKILL-035 sj-apply reads the review line
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names the `review:` line, `plan`, `per-task`, `final` and `rounds`, and says a `DONE_WITH_CONCERNS` task is always reviewed
