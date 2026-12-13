## ADDED Requirements

### Requirement: The PR comment lists files excluded by non_source
The markdown gate comment SHALL show the `excluded <n> files by non_source` line, under an
**Info** heading, when there is one.

#### Scenario: CI-019 The comment lists files excluded by non_source
- **WHEN** `specjutsu.toml` has `non_source = ["infra/**"]`, a change edits only `infra/main.tf`, and `sj gate --format markdown` runs
- **THEN** the body contains `excluded 1 file by non_source: infra/main.tf` and the exit code is 0
