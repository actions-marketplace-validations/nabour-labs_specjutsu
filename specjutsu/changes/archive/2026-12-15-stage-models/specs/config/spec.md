## ADDED Requirements

### Requirement: [models] sets the model and effort per stage
`specjutsu.toml` MAY have a `[models]` table with entries for the stages `explore`, `tests`,
`review`, `implement` and `finish`, each an inline table with an optional `model` and an
optional `effort`. A stage left out SHALL inherit the session's model. An unknown stage or key
SHALL be a config error. `effort` SHALL be one of `low`, `medium`, `high`, `xhigh` or `max`.
`model` SHALL start with a letter or digit and hold only letters, digits, `.`, `_`, `:`, `-`,
`[` and `]`.

#### Scenario: CONF-058 Stage models are read
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { model = "opus", effort = "medium" }` and `finish = { effort = "low" }`
- **THEN** the loaded config gives stage `tests` model `opus` and effort `medium`, stage `finish` no model and effort `low`, and stage `implement` neither

#### Scenario: CONF-059 An unknown stage is an error
- **WHEN** `specjutsu.toml` has `[models]` with `plan = { model = "opus" }`
- **THEN** loading it fails with `specjutsu.toml: models: unknown stage `plan` (known: explore, tests, review, implement, finish)`

#### Scenario: CONF-060 An unknown effort is an error
- **WHEN** `specjutsu.toml` has `[models]` with `tests = { effort = "huge" }`
- **THEN** loading it fails with `specjutsu.toml: models.tests: unknown effort `huge` (known: low, medium, high, xhigh, max)`

#### Scenario: CONF-061 A model name that is not a name is an error
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "opus 5" }`
- **THEN** loading it fails with an error that starts `specjutsu.toml: models.review: model `opus 5``

### Requirement: [review] sets when changes are reviewed
`specjutsu.toml` MAY have a `[review]` table with `plan` (default false), `per_task` (default
true), `final` (default true) and `max_rounds` (a whole number from 1 to 10, default 3).
`per_task = false` together with `final = false` SHALL be a config error, so some review always
runs.

#### Scenario: CONF-062 No review at all is refused
- **WHEN** `specjutsu.toml` has `[review]` with `per_task = false` and `final = false`
- **THEN** loading it fails with `specjutsu.toml: [review] per_task and final cannot both be false; some review must run`

#### Scenario: CONF-063 max_rounds must be between 1 and 10
- **WHEN** `specjutsu.toml` has `[review]` with `max_rounds = 0`
- **THEN** loading it fails with `specjutsu.toml: review.max_rounds must be a whole number from 1 to 10, got 0`
