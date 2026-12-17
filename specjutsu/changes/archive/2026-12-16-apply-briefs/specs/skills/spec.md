## ADDED Requirements

### Requirement: sj-apply dispatches with briefs
The installed `sj-apply` skill SHALL have the controller dispatch each subagent with the
output of `sj next --brief <stage>` for that task, sent unchanged apart from what the
controller appends (earlier tasks' interfaces or decisions; a re-review's findings), and name
`--task` and `--since`. It SHALL tell the final reviewer that each task was reviewed on its
own and to look for what crosses tasks. The re-review prompt SHALL end with the line after which the controller appends the
findings.

#### Scenario: SKILL-038 sj-apply sends the printed brief
- **WHEN** the installed `sj-apply` skill is read
- **THEN** it names `sj next --brief tests`, `sj next --brief implement`, `sj next --brief review`, `sj next --brief re-review`, `--task` and `--since`, says to send the brief unchanged, and says the final review looks for what crosses tasks; and the installed `re-review-prompt.md` ends with the line `Earlier findings, as the reviewer wrote them:`

### Requirement: Writing good tests stays small
The installed `sj-apply/writing-good-tests.md` SHALL be at most 6,000 bytes.

#### Scenario: SKILL-039 writing-good-tests.md fits 6,000 bytes
- **WHEN** the installed `sj-apply/writing-good-tests.md` is read
- **THEN** it is at most 6,000 bytes and still has its infrastructure and fast-tests sections
