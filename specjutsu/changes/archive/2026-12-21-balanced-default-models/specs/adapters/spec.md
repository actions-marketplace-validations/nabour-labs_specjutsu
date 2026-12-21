## MODIFIED Requirements

### Requirement: The Claude Code adapter writes a subagent per dispatched stage
The Claude Code adapter SHALL write `.claude/agents/sj-tests.md`, `sj-single.md`, `sj-implement.md`,
`sj-review.md` and `sj-finish.md`, each with `name` set to its file name, a `description`, a
`tools` line naming the tools the agent may use, and `model` set to its stage's model from
`[models]`, which for a stage left out is its balanced model, or `inherit` when a listed stage
sets none, and an `effort` line only when the stage has one.
`sj-single` SHALL take the `tests` stage's model and effort. The `tools` line SHALL come right
after `description` and SHALL be, for `sj-review`,
`tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop`, and for each of the other four,
`tools: Read, Grep, Glob, Edit, Write, Bash, Skill, Monitor, TaskStop`. No agent's `tools`
line SHALL name `Agent`, `Task`, `NotebookEdit` or any tool starting `mcp__`. They SHALL carry
the generated-file marker, be kept when edited by hand (unless `--force`), and be removed with
the adapter when unedited.

#### Scenario: ADAPT-080 [keep] Each stage gets an agent with its model
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `implement = { model = "sonnet" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-tests.md` has the frontmatter lines `name: sj-tests`, `model: opus` and `effort: medium`, `.claude/agents/sj-implement.md` has `model: sonnet` and no `effort:` line, and `.claude/agents/sj-review.md` and `.claude/agents/sj-finish.md` exist

#### Scenario: ADAPT-081 A stage left out runs on its balanced model
- **WHEN** `specjutsu.toml` has no `[models]` table and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-implement.md` has `model: claude-sonnet-5-5` and `effort: medium`, `.claude/agents/sj-review.md` has `model: claude-opus-5-5` and `effort: medium`

#### Scenario: ADAPT-127 A stage set to inherit runs on the session's model
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "inherit" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-review.md` has `model: inherit` and no `effort:` line, and `.claude/agents/sj-implement.md`, whose stage is left out, has `model: claude-sonnet-5-5` and `effort: medium`

#### Scenario: ADAPT-082 [keep] Removing the adapter removes unedited agents
- **WHEN** `sj init --agents claude` ran, `.claude/agents/sj-tests.md` was then edited by hand, and `sj init --remove-agents claude` runs
- **THEN** `.claude/agents/sj-implement.md` is gone and `.claude/agents/sj-tests.md` is kept with its edit

#### Scenario: ADAPT-106 [keep] The single agent runs on the tests model
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `implement = { model = "sonnet" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-single.md` has the frontmatter lines `name: sj-single`, `model: opus` and `effort: medium`

#### Scenario: ADAPT-107 [keep] The reviewer gets no edit tools
- **WHEN** `sj init --agents claude` runs
- **THEN** the frontmatter of `.claude/agents/sj-review.md` has the line `tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop`, and that line names none of `Edit`, `Write` and `NotebookEdit`

#### Scenario: ADAPT-108 [keep] The writers get edit tools
- **WHEN** `sj init --agents claude` runs
- **THEN** the frontmatter of each of `.claude/agents/sj-tests.md`, `sj-single.md`, `sj-implement.md` and `sj-finish.md` has the line `tools: Read, Grep, Glob, Edit, Write, Bash, Skill, Monitor, TaskStop`

#### Scenario: ADAPT-109 [keep] No agent can start subagents or call MCP tools
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "opus", effort = "high" }`, and `sj init --agents claude` runs
- **THEN** each of the five agents has exactly one `tools:` frontmatter line, it is the line right after `description:`, and it names neither `Agent` nor `Task` and nothing starting `mcp__`; in `.claude/agents/sj-review.md` it is followed by `model: opus` and then `effort: high`

#### Scenario: ADAPT-110 [keep] sj update adds the tools line and keeps hand-edited agents
- **WHEN** `sj init --agents claude` ran, then the `tools:` line was taken out of `.claude/agents/sj-review.md` and its generated-file marker rewritten to match, as an older `sj` wrote it, `.claude/agents/sj-tests.md` was edited by hand to add `mcp__github__*` to its `tools:` line, and `sj update` runs twice
- **THEN** the first run prints `updated .claude/agents/sj-review.md` and `modified .claude/agents/sj-tests.md (kept; sj update --force replaces it)`, `sj-review.md` has `tools: Read, Grep, Glob, Bash, Skill, Monitor, TaskStop` again, `sj-tests.md` keeps `mcp__github__*`, and the second run changes no file

### Requirement: Claude Code skills carry their stage's model
The Claude Code copy of a skill SHALL have `model:` and `effort:` frontmatter lines, after
`description`, for each one its stage has, a stage left out of `[models]` having its balanced
model and effort, except that `model = "inherit"` SHALL write no `model:` line while an effort
set beside it is still written: explore for `sj-explore`, `sj-propose` and
`sj-clarify`; review for `sj-review`; finish for `sj-verify` and `sj-finish`. The copy under
`.agents/skills/` SHALL have neither. `sj update` SHALL rewrite unedited skills and agents when
`[models]` changes, and an invalid `specjutsu.toml` SHALL stop it before anything is written.

#### Scenario: ADAPT-083 [keep] The explore model goes on the planning skills
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "opus", effort = "high" }`, and `sj init --agents claude,codex` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md`, `.claude/skills/sj-propose/SKILL.md` and `.claude/skills/sj-clarify/SKILL.md` have the lines `model: opus` and `effort: high`, `.claude/skills/sj-apply/SKILL.md` has neither, and `.agents/skills/sj-explore/SKILL.md` has neither

#### Scenario: ADAPT-084 [keep] sj update follows a model change
- **WHEN** after ADAPT-083 the `explore` model is changed to `sonnet` and `sj update` runs twice
- **THEN** the first run prints `updated .claude/skills/sj-explore/SKILL.md` and the file has `model: sonnet`, and the second prints `adapters up to date`

#### Scenario: ADAPT-085 [keep] An invalid config stops sj update
- **WHEN** the Claude adapter is installed and `specjutsu.toml` gets `[review]` with `per_task = false` and `final = false`, and `sj update` runs
- **THEN** it exits non-zero, prints `[review] per_task and final cannot both be false`, and no file under `.claude/` changes

#### Scenario: ADAPT-128 A stage left out puts its balanced model on its skills
- **WHEN** `specjutsu.toml` has no `[models]` table and `sj init --agents claude` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md` has the frontmatter lines `model: claude-opus-5-5` and `effort: high`, and `.claude/skills/sj-verify/SKILL.md` has `model: claude-sonnet-5-5` and `effort: low`

#### Scenario: ADAPT-129 A stage set to inherit writes no skill model line
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "inherit", effort = "high" }` and `review = { model = "inherit" }`, and `sj init --agents claude` runs
- **THEN** `.claude/skills/sj-explore/SKILL.md` has the frontmatter line `effort: high` and no `model:` line, and `.claude/skills/sj-review/SKILL.md` has no `model:` or `effort:` line
