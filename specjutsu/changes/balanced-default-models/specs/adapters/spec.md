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
- **THEN** `.claude/agents/sj-implement.md` has `model: claude-sonnet-5-5` and `effort: medium`, `.claude/agents/sj-review.md` has `model: claude-opus-5-5` and `effort: medium`, and `.claude/skills/sj-explore/SKILL.md` has the frontmatter lines `model: claude-opus-5-5` and `effort: high`

#### Scenario: ADAPT-127 A stage set to inherit runs on the session's model
- **WHEN** `specjutsu.toml` has `[models]` with `explore = { model = "inherit" }` and `review = { model = "inherit" }`, and `sj init --agents claude` runs
- **THEN** `.claude/agents/sj-review.md` has `model: inherit` and no `effort:` line, and `.claude/skills/sj-explore/SKILL.md` and `.claude/skills/sj-review/SKILL.md` have no `model:` or `effort:` line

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
