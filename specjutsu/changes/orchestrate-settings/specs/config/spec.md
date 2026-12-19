## ADDED Requirements

### Requirement: [orchestrate] sets how sj-orchestrate runs
`specjutsu.toml` MAY have an `[orchestrate]` table with `usage` (true or false, default false),
`token_budget` (a whole number of tokens per feature, at least 1, allowed only with `usage = true`),
`backlog` (a path relative to the repository root) and `issue_label` (a non-empty GitHub label). Any
other key SHALL be a config error naming it.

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
