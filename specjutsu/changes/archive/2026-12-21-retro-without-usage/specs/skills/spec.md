## ADDED Requirements

### Requirement: sj-retro goes on when sj usage can't run
The installed `sj-retro/SKILL.md` SHALL tell the agent to go on without usage when `sj usage` is
missing or fails, as it does when `sj usage` finds no session, and SHALL name sj 0.8.0 as the
release that added the command.

#### Scenario: SKILL-139 The retro goes on when sj usage is missing or fails
- **WHEN** the `sj usage` item of the installed `sj-retro/SKILL.md` is read, as by an agent whose sj 0.7.1 answers `unrecognized subcommand 'usage'`
- **THEN** it says "Do the same when `sj usage` is missing (it was added in sj 0.8.0) or fails", straight after the no-session rule

#### Scenario: SKILL-140 [keep] The retro still goes on when sj usage finds no session
- **WHEN** the `sj usage` item of the installed `sj-retro/SKILL.md` is read
- **THEN** it says "When `sj usage` finds no session, go on without usage"
