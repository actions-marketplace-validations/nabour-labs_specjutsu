## ADDED Requirements

### Requirement: Subagents run sj test one run at a time
The installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md`
SHALL each tell the agent to run `sj test` one run at a time and, when a run is moved to the
background, to wait for it to finish and not start a second copy.

#### Scenario: SKILL-055 The prompts say to run sj test one at a time
- **WHEN** the installed `test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` are read
- **THEN** each says to run `sj test` "one at a time" and not to start "a second copy" of a run that moved to the background
