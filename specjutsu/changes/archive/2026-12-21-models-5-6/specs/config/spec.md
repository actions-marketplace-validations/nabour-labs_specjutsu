## MODIFIED Requirements

### Requirement: [models] sets the model and effort per stage
`specjutsu.toml` MAY have a `[models]` table with entries for the stages `explore`, `tests`,
`review`, `implement` and `finish`, each an inline table with an optional `model` and an
optional `effort`. A stage left out SHALL run on its balanced model and effort: explore
`claude-opus-5-6`/`high`, tests `claude-sonnet-5-6`/`high`, review `claude-opus-5-6`/`medium`,
implement `claude-sonnet-5-6`/`medium` and finish `claude-sonnet-5-6`/`low`. A listed stage
SHALL use only the fields it lists, and `model = "inherit"` SHALL mean the session's model.
An unknown stage or key SHALL be a config error. `effort` SHALL be one of `low`, `medium`,
`high`, `xhigh` or `max`. `model` SHALL start with a letter or digit and hold only letters,
digits, `.`, `_`, `:`, `-`, `[` and `]`.

#### Scenario: CONF-058 Stage models are read
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `finish = { effort = "low" }`
- **THEN** the loaded config gives stage `tests` model `opus` and effort `medium`, stage `finish` no model and effort `low`, and stage `implement`, which is left out, model `claude-sonnet-5-6` and effort `medium`

#### Scenario: CONF-059 An unknown stage is an error
- **WHEN** `specjutsu.toml` has `[models]` with `plan = { model = "opus" }`
- **THEN** loading it fails with `specjutsu.toml: models: unknown stage `plan` (known: explore, tests, review, implement, finish)`

#### Scenario: CONF-060 An unknown effort is an error
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { effort = "huge" }`
- **THEN** loading it fails with `specjutsu.toml: models.tests: unknown effort `huge` (known: low, medium, high, xhigh, max)`

#### Scenario: CONF-061 A model name that is not a name is an error
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "opus 5" }`
- **THEN** loading it fails with an error that starts `specjutsu.toml: models.review: model `opus 5``

#### Scenario: CONF-088 No [models] table gives every stage the balanced set
- **WHEN** `specjutsu.toml` has no `[models]` table
- **THEN** the loaded config gives explore `claude-opus-5-6`/`high`, tests `claude-sonnet-5-6`/`high`, review `claude-opus-5-6`/`medium`, implement `claude-sonnet-5-6`/`medium` and finish `claude-sonnet-5-6`/`low`

#### Scenario: CONF-089 A listed stage takes nothing from the balanced set
- **WHEN** `specjutsu.toml` has `[models]` with `explore = {}` and `review = { model = "inherit" }`
- **THEN** the loaded config gives stage `explore` no model and no effort, stage `review` model `inherit` and no effort, and stage `implement`, which is left out, model `claude-sonnet-5-6` and effort `medium`

### Requirement: init and adopt suggest the recommended stage models
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL write, after the settings of
`specjutsu.toml`, the default `[models]` set commented out: a `# [models]` line, then one line
per stage in the order explore, tests, review, implement, finish, each `# <stage> = { model =
"<model>", effort = "<effort>" }` with explore `claude-opus-5-6`/`high`, tests
`claude-sonnet-5-6`/`high`, review `claude-opus-5-6`/`medium`, implement
`claude-sonnet-5-6`/`medium` and finish `claude-sonnet-5-6`/`low`. The commented lines SHALL
match the defaults every stage runs on, and removing their leading `# ` SHALL give a valid
`[models]` table with the same values.

#### Scenario: CONF-071 Init writes the default models commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` contains the lines `# [models]` and `# explore = { model = "claude-opus-5-6", effort = "high" }` through `# finish = { model = "claude-sonnet-5-6", effort = "low" }` in stage order, and loading it gives each stage the model and effort on its commented line

#### Scenario: CONF-072 Adopt writes the same commented models
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain `# [models]` and `# review = { model = "claude-opus-5-6", effort = "medium" }`

#### Scenario: CONF-073 The uncommented suggestion is a valid [models] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [models]` line and the five stage lines after it
- **THEN** loading `specjutsu.toml` gives explore `claude-opus-5-6`/`high`, tests `claude-sonnet-5-6`/`high`, review `claude-opus-5-6`/`medium`, implement `claude-sonnet-5-6`/`medium` and finish `claude-sonnet-5-6`/`low`

### Requirement: init and adopt suggest the orchestrator's settings
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL end `specjutsu.toml` with the
recommended `[orchestrate]` settings commented out, after the commented `[models]` set: the lines
`# [orchestrate]`, `# usage = true`, `# model = "claude-opus-5-6"`, `# effort = "medium"`,
`# feature_model = "claude-fable-5-2"` and `# feature_effort = "high"`, in that order. The
commented lines SHALL leave `[orchestrate]` unset, and removing their leading `# ` SHALL give a
valid `[orchestrate]` table.

#### Scenario: CONF-084 Init writes the orchestrator's settings commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` has, after the `# finish = { model = "claude-sonnet-5-6", effort = "low" }` line, the consecutive lines `# [orchestrate]`, `# usage = true`, `# model = "claude-opus-5-6"`, `# effort = "medium"`, `# feature_model = "claude-fable-5-2"` and `# feature_effort = "high"`, and loading it gives `usage` false and no model or effort for the orchestrator or the features

#### Scenario: CONF-085 Adopt writes the same commented orchestrator settings
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain the lines `# [orchestrate]` and `# feature_model = "claude-fable-5-2"`

#### Scenario: CONF-086 The uncommented orchestrator suggestion is a valid [orchestrate] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [orchestrate]` line and the five lines after it
- **THEN** loading `specjutsu.toml` gives `usage` true, model `claude-opus-5-6`, effort `medium`, feature model `claude-fable-5-2` and feature effort `high`
