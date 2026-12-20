## MODIFIED Requirements

### Requirement: [review] sets when changes are reviewed
`specjutsu.toml` MAY have a `[review]` table with `plan` (default true), `per_task` (default
true), `final` (default true) and `max_rounds` (a whole number from 1 to 10, default 3).
`per_task = false` together with `final = false` SHALL be a config error, so some review always
runs.

#### Scenario: CONF-062 [keep] No review at all is refused
- **WHEN** `specjutsu.toml` has `[review]` with `per_task = false` and `final = false`
- **THEN** loading it fails with `specjutsu.toml: [review] per_task and final cannot both be false; some review must run`

#### Scenario: CONF-063 [keep] max_rounds must be between 1 and 10
- **WHEN** `specjutsu.toml` has `[review]` with `max_rounds = 0`
- **THEN** loading it fails with `specjutsu.toml: review.max_rounds must be a whole number from 1 to 10, got 0`
