## ADDED Requirements

### Requirement: The test-writer allows an assertion a MODIFIED scenario dropped
The installed `sj-apply/test-writer-prompt.md` and `single-prompt.md` SHALL each say that when
a MODIFIED scenario drops or narrows a THEN clause, so a test linked to it loses an assertion,
the red commit's message carries a `Specjutsu-Allow: weakened-test <file> › <test> — <reason>`
trailer whose reason names where the clause went, and that any other lost assertion is
reported `BLOCKED`.

#### Scenario: SKILL-131 A dropped THEN clause gets a trailer in the red commit
- **WHEN** the installed `sj-apply/test-writer-prompt.md` and `single-prompt.md` are read
- **THEN** each names a MODIFIED scenario that drops or narrows a THEN clause, `Specjutsu-Allow: weakened-test <file> › <test> — <reason>` in the red commit's message with the reason naming where the clause went, and `BLOCKED` for any other lost assertion

## MODIFIED Requirements

### Requirement: sj-retro records what is left open
Outside a batch, the installed `sj-retro/SKILL.md` SHALL write the proposals that got no answer,
and each issue-ready report, to `<spec_root>/changes/archive/<date>-<change>/retro.md`, always written as that full path
(a bare file name would read as a missing reference to the skill check). It SHALL commit that file and the approved
changes on a branch of their own, started from the latest `origin/<default>` after `git fetch`, with a follow-up PR,
following `sj-finish`'s asks for the push and the PR. With nothing to record and nothing
approved, it SHALL make no branch and no file.

#### Scenario: SKILL-112 Open proposals and reports are written down
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `<spec_root>/changes/archive/<date>-<change>/retro.md` as the file for unanswered proposals and issue-ready reports outside a batch, says that file and the approved changes go on their own branch and PR with the push and the PR each asked for, and says to make neither when there is nothing to record or apply
- **AND** it says that branch starts from the latest `origin/<default>` after `git fetch`
