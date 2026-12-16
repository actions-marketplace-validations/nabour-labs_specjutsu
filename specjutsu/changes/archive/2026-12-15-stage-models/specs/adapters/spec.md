## ADDED Requirements

### Requirement: The Claude Code adapter writes a subagent per dispatched stage
The Claude Code adapter SHALL write `.claude/agents/sj-tests.md`, `sj-implement.md`,
`sj-review.md` and `sj-finish.md`, each with `name` set to its file name, a `description`, and
`model` set to its stage's model from `[models]`, or `inherit` when none is set, and an
`effort` line only when the stage sets one. They SHALL carry the generated-file marker, be kept
when edited by hand (unless `--force`), and be removed with the adapter when unedited.

#### Scenario: ADAPT-080 Each stage gets an agent with its model
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `implement = { model = "sonnet" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-tests.md` has the frontmatter lines `name: sj-tests`, `model: opus` and `effort: medium`, `.claude/agents/sj-implement.md` has `model: sonnet` and no `effort:` line, and `.claude/agents/sj-review.md` and `.claude/agents/sj-finish.md` exist

#### Scenario: ADAPT-081 A stage left out inherits
- **WHEN** `specjutsu.toml` has no `[models]` table and `sj init --agents claude` runs
- **THEN** each of the four agents has `model: inherit` and no `effort:` line, and no file under `.claude/skills/` has a `model:` or `effort:` line

#### Scenario: ADAPT-082 Removing the adapter removes unedited agents
- **WHEN** `sj init --agents claude` ran, `.claude/agents/sj-tests.md` was then edited by hand, and `sj init --remove-agents claude` runs
- **THEN** `.claude/agents/sj-implement.md` is gone and `.claude/agents/sj-tests.md` is kept with its edit

### Requirement: Claude Code skills carry their stage's model
The Claude Code copy of a skill SHALL have `model:` and `effort:` frontmatter lines, after
`description`, for each one its stage sets: explore for `sj-explore`, `sj-propose` and
`sj-clarify`; review for `sj-review`; finish for `sj-verify` and `sj-finish`. The copy under
`.agents/skills/` SHALL have neither. `sj update` SHALL rewrite unedited skills and agents when
`[models]` changes, and an invalid `specjutsu.toml` SHALL stop it before anything is written.

#### Scenario: ADAPT-083 The explore model goes on the planning skills
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "opus", effort = "high" }`, and `sj init --agents claude,codex` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md`, `.claude/skills/sj-propose/SKILL.md` and `.claude/skills/sj-clarify/SKILL.md` have the lines `model: opus` and `effort: high`, `.claude/skills/sj-apply/SKILL.md` has neither, and `.agents/skills/sj-explore/SKILL.md` has neither

#### Scenario: ADAPT-084 sj update follows a model change
- **WHEN** after ADAPT-083 the `explore` model is changed to `sonnet` and `sj update` runs twice
- **THEN** the first run prints `updated .claude/skills/sj-explore/SKILL.md` and the file has `model: sonnet`, and the second prints `adapters up to date`

#### Scenario: ADAPT-085 An invalid config stops sj update
- **WHEN** the Claude adapter is installed and `specjutsu.toml` gets `[review]` with `per_task = false` and `final = false`, and `sj update` runs
- **THEN** it exits non-zero, prints `[review] per_task and final cannot both be false`, and no file under `.claude/` changes
