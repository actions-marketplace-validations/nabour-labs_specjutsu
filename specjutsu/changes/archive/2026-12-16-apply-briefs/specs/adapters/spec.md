## ADDED Requirements

### Requirement: The Claude Code subagents work from the brief
The `sj-tests`, `sj-implement` and `sj-review` agents the Claude Code adapter writes SHALL say
that the brief the controller sends (from `sj next --brief`) is complete, so they open no
prompt file and read no change folder beyond it, and SHALL say never to wait on a command with
`sleep`: run it in the foreground with a timeout long enough, or in the background and wait
for it to finish.

#### Scenario: ADAPT-088 The agents name the brief and forbid sleep-polling
- **WHEN** `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-tests.md`, `sj-implement.md` and `sj-review.md` each name `sj next --brief` and `sleep`, and none names a file ending in `-prompt.md`
