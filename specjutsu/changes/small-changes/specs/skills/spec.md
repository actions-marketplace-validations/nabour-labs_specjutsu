## ADDED Requirements

### Requirement: sj-review has a final mode
The installed `sj-review` skill SHALL have a final mode for the review of a whole change whose
tasks were each reviewed already. It SHALL check what crosses tasks: names and output formats
shared between tasks, docs against behaviour, and the change's spec deltas against each other
and against `specs/`. It SHALL say that when tasks were not reviewed one by one, the review is
a full review instead.

#### Scenario: SKILL-043 sj-review reviews across tasks
- **WHEN** the installed `sj-review` skill is read
- **THEN** it has a `## Final mode` section that names `per-task`, shared names, docs against behaviour, and spec deltas against each other and against `specs/`, and says to do a full review when `review:` does not list `per-task`

### Requirement: sj-apply reviews what no task review has seen
The installed `sj-apply` skill SHALL run the final review in `sj-review`'s final mode. When the
`review:` line lists `per-task` and not `final`, it SHALL send any fix committed after the
task's review to a fresh reviewer before finishing.

#### Scenario: SKILL-044 sj-apply reviews a late fix when there is no final review
- **WHEN** the installed `sj-apply` skill is read
- **THEN** its final-review section names final mode, and it says that without `final` a fix made after the task's review, such as one for `green-on-base`, goes to a fresh `sj-review`

### Requirement: Planning skills have a small path
The installed `sj-propose` skill SHALL define a small change as one scenario and one task, with
no new flag, config key or public API and no deviation from a principle. For a small change it
SHALL scaffold with `sj spec new --small` and write no design.md, and it SHALL say to delete the
`Size: small` line and write the design once any of those stops being true. The installed
`sj-explore` skill SHALL skip brainstorming and the section-by-section design for a small change
and hand over to `sj-propose`. The installed `sj-clarify` skill SHALL NOT ask for a design.md on
a small change, and SHALL still read its `(no-scenario: …)` tasks for hidden decisions.

#### Scenario: SKILL-045 sj-propose names the small path and its limits
- **WHEN** the installed `sj-propose` skill is read
- **THEN** it names `sj spec new --small`, one scenario, one task, flag, config key, public API and principle, and says to delete `Size: small` and write design.md when the change stops being small

#### Scenario: SKILL-046 sj-explore skips brainstorming for a small change
- **WHEN** the installed `sj-explore` skill is read
- **THEN** it says that a small change skips brainstorming and the section-by-section design and goes to `sj-propose`, and it still tells the agent to go wide for any other change

#### Scenario: SKILL-047 sj-clarify keeps its hidden-decision check on a small change
- **WHEN** the installed `sj-clarify` skill is read
- **THEN** it says a small change needs no design.md, and that its `(no-scenario: …)` tasks are still read for hidden decisions

### Requirement: The agent blocks name the small path
The CLAUDE.md block and the AGENTS.md block that `sj init` writes SHALL each say that a
one-scenario fix starts with `sj spec new --small`.

#### Scenario: SKILL-048 Both blocks point at the small path
- **WHEN** the shipped `CLAUDE.block.md` and `AGENTS.block.md` are read
- **THEN** each has a line naming `sj spec new --small` and a one-scenario fix

## MODIFIED Requirements

### Requirement: sj-apply reviews every task with a fresh subagent
`sj-apply` SHALL send each task, sequential or `[P]`, to an implementer subagent using `implementer-prompt.md`, then to a fresh task-reviewer subagent using `task-reviewer-prompt.md`. Findings SHALL go back to the implementer and then to a fresh re-reviewer using `re-review-prompt.md`, for at most 3 rounds before the agent asks the user. Only the main agent SHALL run `sj task done`, and only after the reviewer approves. When every task is done and the `review:` line lists `final`, `sj-apply` SHALL run `sj-review` over the whole change in a fresh subagent.

#### Scenario: SKILL-011 sj-apply names the per-task review loop
- **WHEN** the skill check reads an `sj-apply` that has the main agent review the diffs itself, names no `task-reviewer-prompt.md` or `re-review-prompt.md`, and gives no round limit
- **THEN** the check reports `sj-apply: does not name task-reviewer-prompt.md`, `sj-apply: does not name re-review-prompt.md`, `sj-apply: does not send each task to a fresh reviewer subagent` and `sj-apply: does not limit the fix loop to 3 rounds`, and the shipped `sj-apply` reports none of them

#### Scenario: SKILL-012 The task reviewer works from evidence, not the implementer's report
- **WHEN** the skill check reads a `task-reviewer-prompt.md` that passes on the implementer's summary and never names `sj verify`
- **THEN** the check reports `sj-apply: task-reviewer-prompt.md does not name sj verify` and `sj-apply: task-reviewer-prompt.md does not say to ignore the implementer's report`; the shipped prompt names the scenario text, `git diff`, `sj verify`, the question whether the test fails without the change, and the verdicts `APPROVED` and `CHANGES_REQUESTED`

#### Scenario: SKILL-013 The implementer reports a status and never closes the task
- **WHEN** the skill check reads an `implementer-prompt.md` that tells the implementer to run `sj task done`
- **THEN** the check reports `sj-apply: implementer-prompt.md runs sj task done`; the shipped prompt names `sj test` and the statuses `DONE`, `DONE_WITH_CONCERNS`, `BLOCKED` and `NEEDS_CONTEXT`

### Requirement: sj-apply dispatches with briefs
The installed `sj-apply` skill SHALL have the controller dispatch each subagent with the
output of `sj next --brief <stage>` for that task, sent unchanged apart from what the
controller appends (earlier tasks' interfaces or decisions; a re-review's findings), and name
`--task` and `--since`. It SHALL give the final reviewer the `review:` line and, when that line
lists `per-task`, tell it that each task was reviewed on its own, so it looks for what crosses
tasks. The re-review prompt SHALL end with the line after which the controller appends the
findings.

#### Scenario: SKILL-038 sj-apply sends the printed brief
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names `sj next --brief tests`, `sj next --brief implement`, `sj next --brief review`, `sj next --brief re-review`, `--task` and `--since`, says to send the brief unchanged, and says the final review looks for what crosses tasks; and the installed `re-review-prompt.md` ends with the line `Earlier findings, as the reviewer wrote them:`
