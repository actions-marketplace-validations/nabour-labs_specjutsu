## MODIFIED Requirements

### Requirement: [review] sets when changes are reviewed
`specjutsu.toml` MAY have a `[review]` table with `plan` (default true), `per_task` (default
true), `final` (default true) and `max_rounds` (a whole number from 1 to 10, default 2, so a task gets at most two review rounds before the agent asks the user).
`per_task = false` together with `final = false` SHALL be a config error, so some review always
runs.

#### Scenario: CONF-062 No review at all is refused
- **WHEN** `specjutsu.toml` has `[review]` with `per_task = false` and `final = false`
- **THEN** loading it fails with `specjutsu.toml: [review] per_task and final cannot both be false; some review must run`

#### Scenario: CONF-063 max_rounds must be between 1 and 10
- **WHEN** `specjutsu.toml` has `[review]` with `max_rounds = 0`
- **THEN** loading it fails with `specjutsu.toml: review.max_rounds must be a whole number from 1 to 10, got 0`

### Requirement: init and adopt suggest the recommended stage models
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL write, after the settings of
`specjutsu.toml`, the recommended `[models]` set commented out: a `# [models]` line, then one line
per stage in the order explore, tests, review, implement, finish, each `# <stage> = { model =
"<model>", effort = "<effort>" }` with explore `claude-opus-5-5`/`high`, tests
`claude-sonnet-5-5`/`high`, review `claude-opus-5-5`/`medium`, implement
`claude-sonnet-5-5`/`medium` and finish `claude-sonnet-5-5`/`low`. The commented lines SHALL leave
every stage inheriting the session's model, and removing their leading `# ` SHALL give a valid
`[models]` table.

#### Scenario: CONF-071 Init writes the recommended models commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` contains the lines `# [models]` and `# explore = { model = "claude-opus-5-5", effort = "high" }` through `# finish = { model = "claude-sonnet-5-5", effort = "low" }` in stage order, and loading it gives no stage a model or an effort

#### Scenario: CONF-072 Adopt writes the same commented models
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain `# [models]` and `# review = { model = "claude-opus-5-5", effort = "medium" }`

#### Scenario: CONF-073 The uncommented suggestion is a valid [models] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [models]` line and the five stage lines after it
- **THEN** loading `specjutsu.toml` gives explore `claude-opus-5-5`/`high`, tests `claude-sonnet-5-5`/`high`, review `claude-opus-5-5`/`medium`, implement `claude-sonnet-5-5`/`medium` and finish `claude-sonnet-5-5`/`low`
