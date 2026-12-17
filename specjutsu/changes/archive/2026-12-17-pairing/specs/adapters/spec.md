## MODIFIED Requirements

### Requirement: The Claude Code adapter writes a subagent per dispatched stage
The Claude Code adapter SHALL write `.claude/agents/sj-tests.md`, `sj-single.md`, `sj-implement.md`,
`sj-review.md` and `sj-finish.md`, each with `name` set to its file name, a `description`, and
`model` set to its stage's model from `[models]`, or `inherit` when none is set, and an
`effort` line only when the stage sets one. `sj-single` SHALL take the `tests` stage's model
and effort. They SHALL carry the generated-file marker, be kept
when edited by hand (unless `--force`), and be removed with the adapter when unedited.

#### Scenario: ADAPT-080 Each stage gets an agent with its model
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `implement = { model = "sonnet" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-tests.md` has the frontmatter lines `name: sj-tests`, `model: opus` and `effort: medium`, `.claude/agents/sj-implement.md` has `model: sonnet` and no `effort:` line, and `.claude/agents/sj-review.md` and `.claude/agents/sj-finish.md` exist

#### Scenario: ADAPT-081 A stage left out inherits
- **WHEN** `specjutsu.toml` has no `[models]` table and `sj init --agents claude` runs
- **THEN** each of the five agents has `model: inherit` and no `effort:` line, and no file under `.claude/skills/` has a `model:` or `effort:` line

#### Scenario: ADAPT-082 Removing the adapter removes unedited agents
- **WHEN** `sj init --agents claude` ran, `.claude/agents/sj-tests.md` was then edited by hand, and `sj init --remove-agents claude` runs
- **THEN** `.claude/agents/sj-implement.md` is gone and `.claude/agents/sj-tests.md` is kept with its edit

#### Scenario: ADAPT-106 The single agent runs on the tests model
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `implement = { model = "sonnet" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-single.md` has the frontmatter lines `name: sj-single`, `model: opus` and `effort: medium`
