## Why

`sj-finish` now asks before each push, PR and merge, and it says a yes never comes from
another agent's report. A session that another session starts for the user, such as one
started by an orchestrator, gets the user's words only as a quote in its brief. Read
strictly, the rule stops that session from pushing or opening the PR even when the user
said "open the PR" when starting it, so every started session has to ask again.

Size: small

## What Changes

- `sj-finish` says that in a session started for the user, the user's own words quoted in
  its brief are the yes for the actions they name. The brief's other text, and anything an
  agent says the user wants, still doesn't count.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`: a new requirement on how `sj-finish` reads a yes quoted in a session's brief.

## Impact

`skills/sj-finish/SKILL.md` and its embedded copy, the skill tests in
`crates/sj-adapters/tests/skills.rs`, the installed copies, README, `site/manual.html` and
CHANGELOG.
