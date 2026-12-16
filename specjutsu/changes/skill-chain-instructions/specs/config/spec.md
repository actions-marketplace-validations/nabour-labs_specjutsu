## ADDED Requirements

### Requirement: init and adopt suggest the recommended stage models
`sj init` and `sj adopt` (also its `--dry-run` output) SHALL end `specjutsu.toml` with the
recommended `[models]` set commented out: a `# [models]` line, then one line per stage in the
order explore, tests, review, implement, finish, each `# <stage> = { model = "<model>",
effort = "<effort>" }` with explore `claude-fable-5-2`/`high`, tests `claude-opus-5-5`/`medium`,
review `claude-opus-5-5`/`high`, implement `claude-sonnet-5-5`/`medium` and finish
`claude-sonnet-5-5`/`low`. The commented lines SHALL leave every stage inheriting the
session's model, and removing their leading `# ` SHALL give a valid `[models]` table.

#### Scenario: CONF-064 Init writes the recommended models commented out
- **WHEN** `sj init` runs in a git repository with no `specjutsu.toml`
- **THEN** `specjutsu.toml` contains the lines `# [models]` and `# explore = { model = "claude-fable-5-2", effort = "high" }` through `# finish = { model = "claude-sonnet-5-5", effort = "low" }` in stage order, and loading it gives no stage a model or an effort

#### Scenario: CONF-065 Adopt writes the same commented models
- **WHEN** `sj adopt --dry-run` and then `sj adopt` run in a repository with a root `Cargo.toml`
- **THEN** both the printed config and the written `specjutsu.toml` contain `# [models]` and `# review = { model = "claude-opus-5-5", effort = "high" }`

#### Scenario: CONF-066 The uncommented suggestion is a valid [models] table
- **WHEN** `sj init` runs and the leading `# ` is removed from the `# [models]` line and the five stage lines after it
- **THEN** loading `specjutsu.toml` gives explore `claude-fable-5-2`/`high`, tests `claude-opus-5-5`/`medium`, review `claude-opus-5-5`/`high`, implement `claude-sonnet-5-5`/`medium` and finish `claude-sonnet-5-5`/`low`
