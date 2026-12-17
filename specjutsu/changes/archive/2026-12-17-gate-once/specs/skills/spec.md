## ADDED Requirements

### Requirement: sj-apply runs the gate once per change
The installed `sj-apply` skill SHALL have the controller run `sj gate --base <default branch>`
once, after the last task is closed and before the final review, and SHALL NOT tell it to run
the gate between tasks. It SHALL send a `green-on-base` scenario to `sj-tests` without reopening
its task, and SHALL have the gate run again when a later fix changes a test or a scenario.

#### Scenario: SKILL-041 sj-apply gates once, before the final review
- **WHEN** the installed `sj-apply` skill is read
- **THEN** `sj gate --base` appears after the task loop and before the final review's `git diff`, the close-the-task step does not name `sj gate`, and the gate step names `green-on-base`, `sj-tests` and running the gate again after a fix changes a test or a scenario

### Requirement: Skills treat awaiting-gate as expected mid-change
The installed `sj-verify` skill SHALL say that an `awaiting-gate` line is expected between a
change's tasks and that `verify: awaiting gate` is not done. The task reviewer and re-reviewer
prompts SHALL say that an `awaiting-gate` line is not a finding.

#### Scenario: SKILL-042 Reviewers do not flag a scenario awaiting the gate
- **WHEN** the installed `sj-verify/SKILL.md`, `task-reviewer-prompt.md` and `re-review-prompt.md` are read
- **THEN** each names `awaiting-gate`, the two prompts say it is not a finding, and `sj-verify` says `verify: awaiting gate` is not done and fits 500 words
