## ADDED Requirements

### Requirement: sj next prints the review settings
`sj next` SHALL print, after the scenarios and before the `principles` line, one line
`review: <parts>` joining with `, ` the parts that apply, in this order: `plan` when
`[review] plan` is true, `per-task` when `per_task` is true, `final` when `final` is true, and
`<max_rounds> rounds`. `sj next --json` SHALL have a `review` object with `plan`, `per_task`,
`final` and `max_rounds`.

#### Scenario: LOOP-106 Default review settings
- **WHEN** `specjutsu.toml` has no `[review]` table and `sj next` runs on a change with an open task
- **THEN** it prints the line `review: per-task, final, 3 rounds`

#### Scenario: LOOP-107 Configured review settings
- **WHEN** `specjutsu.toml` has `[review]` with `plan = true`, `per_task = false` and `max_rounds = 2`, and `sj next --json` and `sj next` run
- **THEN** the text output has the line `review: plan, final, 2 rounds`, and the JSON has `"review": {"plan": true, "per_task": false, "final": true, "max_rounds": 2}`
