## ADDED Requirements

### Requirement: Subagents finish their background work before they report
The installed `sj-apply/implementer-prompt.md` and `single-prompt.md` SHALL each tell the subagent,
before it sends its report, to wait for or stop every background run, watch and timer it started,
not only `sj test` runs. The rule that a background `sj test` run is waited for and its output read SHALL
stay in `test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md`.

#### Scenario: SKILL-137 The implementer reports only once its background runs have ended
- **WHEN** the installed `sj-apply/implementer-prompt.md` and `single-prompt.md` are read
- **THEN** the `## Report` section of each says, ahead of the status lines, "Before you send the report, wait for or stop every background run, watch and timer you started, not only `sj test` runs"

#### Scenario: SKILL-138 [keep] A background sj test run is still waited for
- **WHEN** the installed `sj-apply/test-writer-prompt.md`, `implementer-prompt.md` and `single-prompt.md` are read
- **THEN** the `sj test` rule of each says "If a run moves to the background, wait for it and read its output"
