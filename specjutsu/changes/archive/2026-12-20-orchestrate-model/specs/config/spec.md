## MODIFIED Requirements

### Requirement: [orchestrate] sets how sj-orchestrate runs
`specjutsu.toml` MAY have an `[orchestrate]` table with `usage` (true or false, default false),
`token_budget` (a whole number of tokens per feature, at least 1, allowed only with `usage = true`),
`backlog` (a path relative to the repository root), `issue_label` (a non-empty GitHub label),
`model` and `effort` (the model and effort of the orchestrator's own session) and `feature_model`
and `feature_effort` (those of the feature sessions it starts). A model SHALL be a model name or
alias, checked as in `[models]`; an effort SHALL be `low`, `medium`, `high`, `xhigh` or `max`.
Each of the four is unset by default. Any other key SHALL be a config error naming it.

#### Scenario: CONF-075 Usage is off when the table is absent
- **WHEN** `specjutsu.toml` has no `[orchestrate]` table
- **THEN** the loaded settings have `usage` false and no `token_budget`, `backlog` or `issue_label`

#### Scenario: CONF-076 usage must be true or false
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `usage = "yes"`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.usage must be true or false, got "yes"`

#### Scenario: CONF-077 A token budget needs usage
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `token_budget = 2000000` and no `usage`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.token_budget needs usage = true`

#### Scenario: CONF-078 A token budget is a positive whole number
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `usage = true` and `token_budget = 0`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.token_budget must be a whole number of at least 1, got 0`

#### Scenario: CONF-079 An empty issue label is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `issue_label = ""`
- **THEN** loading it fails with `specjutsu.toml: orchestrate.issue_label must not be empty`

#### Scenario: CONF-080 An unknown key is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `parallel = 2`
- **THEN** the command exits 2 and names `orchestrate.parallel` as an unknown key

#### Scenario: CONF-081 The orchestrator's and the features' model and effort are read
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `model = "claude-opus-5-5"`, `effort = "medium"`, `feature_model = "claude-fable-5-2"` and `feature_effort = "high"`, and then has no `[orchestrate]` table
- **THEN** the first loads with model `claude-opus-5-5`, effort `medium`, feature model `claude-fable-5-2` and feature effort `high`, and the second with none of the four set

#### Scenario: CONF-082 A model that is not a model name is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `model = "opus 5"`, and then with `feature_model = 5` in its place
- **THEN** the first fails with `specjutsu.toml: orchestrate.model must be a model name or alias, got "opus 5"` and the second with `specjutsu.toml: orchestrate.feature_model must be a model name or alias, got 5`

#### Scenario: CONF-083 An unknown effort is an error
- **WHEN** `specjutsu.toml` has `[orchestrate]` with `effort = "extreme"`, and then with `feature_effort = "extreme"` in its place
- **THEN** the first fails with `specjutsu.toml: orchestrate.effort must be low, medium, high, xhigh or max, got "extreme"` and the second with `specjutsu.toml: orchestrate.feature_effort must be low, medium, high, xhigh or max, got "extreme"`

### Requirement: init and adopt suggest the recommended stage models
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL write, after the settings of
`specjutsu.toml`, the recommended `[models]` set commented out: a `# [models]` line, then one line
per stage in the order explore, tests, review, implement, finish, each `# <stage> = { model =
"<model>", effort = "<effort>" }` with explore `claude-fable-5-2`/`high`, tests
`claude-opus-5-5`/`medium`, review `claude-opus-5-5`/`high`, implement
`claude-sonnet-5-5`/`medium` and finish `claude-sonnet-5-5`/`low`. The commented lines SHALL leave
every stage inheriting the session's model, and removing their leading `# ` SHALL give a valid
`[models]` table.

#### Scenario: CONF-071 Init writes the recommended models commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` contains the lines `# [models]` and `# explore = { model = "claude-fable-5-2", effort = "high" }` through `# finish = { model = "claude-sonnet-5-5", effort = "low" }` in stage order, and loading it gives no stage a model or an effort

#### Scenario: CONF-072 Adopt writes the same commented models
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain `# [models]` and `# review = { model = "claude-opus-5-5", effort = "high" }`

#### Scenario: CONF-073 The uncommented suggestion is a valid [models] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [models]` line and the five stage lines after it
- **THEN** loading `specjutsu.toml` gives explore `claude-fable-5-2`/`high`, tests `claude-opus-5-5`/`medium`, review `claude-opus-5-5`/`high`, implement `claude-sonnet-5-5`/`medium` and finish `claude-sonnet-5-5`/`low`

## ADDED Requirements

### Requirement: init and adopt suggest the orchestrator's settings
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL end `specjutsu.toml` with the
recommended `[orchestrate]` settings commented out, after the commented `[models]` set: the lines
`# [orchestrate]`, `# usage = true`, `# model = "claude-opus-5-5"`, `# effort = "medium"`,
`# feature_model = "claude-fable-5-2"` and `# feature_effort = "high"`, in that order. The
commented lines SHALL leave `[orchestrate]` unset, and removing their leading `# ` SHALL give a
valid `[orchestrate]` table.

#### Scenario: CONF-084 Init writes the orchestrator's settings commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` has, after the `# finish = { model = "claude-sonnet-5-5", effort = "low" }` line, the consecutive lines `# [orchestrate]`, `# usage = true`, `# model = "claude-opus-5-5"`, `# effort = "medium"`, `# feature_model = "claude-fable-5-2"` and `# feature_effort = "high"`, and loading it gives `usage` false and no model or effort for the orchestrator or the features

#### Scenario: CONF-085 Adopt writes the same commented orchestrator settings
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain the lines `# [orchestrate]` and `# feature_model = "claude-fable-5-2"`

#### Scenario: CONF-086 The uncommented orchestrator suggestion is a valid [orchestrate] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [orchestrate]` line and the five lines after it
- **THEN** loading `specjutsu.toml` gives `usage` true, model `claude-opus-5-5`, effort `medium`, feature model `claude-fable-5-2` and feature effort `high`
