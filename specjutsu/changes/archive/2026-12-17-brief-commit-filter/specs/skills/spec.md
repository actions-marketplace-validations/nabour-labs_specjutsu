## ADDED Requirements

### Requirement: Review fixes name their scenario
The installed `sj-apply/implementer-prompt.md` SHALL tell the implementer to commit a fix for
review findings as `fix(<ID>): …` with the scenario ID of the task, so that a re-review can
leave out other tasks' commits. The installed `sj-apply/re-review-prompt.md` SHALL have the
reviewer read the task's commits with `git show <commits>` and SHALL NOT have it run
`git diff <BASE>..<HEAD>`, which holds other tasks' changes in a batch of `[P]` tasks.

#### Scenario: SKILL-052 The implementer names the scenario in a review fix
- **WHEN** the installed `implementer-prompt.md` is read
- **THEN** it tells the implementer to commit a fix for review findings as `fix(<ID>): …`

#### Scenario: SKILL-053 The re-review reads the task's commits
- **WHEN** the installed `re-review-prompt.md` is read
- **THEN** it names `git show <commits>` and has no `git diff <BASE>..<HEAD>`
