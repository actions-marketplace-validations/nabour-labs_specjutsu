## MODIFIED Requirements

### Requirement: sj next prints the review settings
`sj next` SHALL print, after the scenarios and before the `principles` line, one line
`review: <parts>` joining with `, ` the parts that apply, in this order: `plan` when
`[review] plan` is true, `per-task` when `per_task` is true, `final` when `final` is true unless `per_task` is true and the change's
`tasks.md` has exactly one task, checked or not, which names a scenario (LOOP-144), and
`<max_rounds> rounds`. `sj next --json` SHALL have a `review` object with `plan`, `per_task`,
`final` and `max_rounds`.

#### Scenario: LOOP-106 Default review settings
- **WHEN** `specjutsu.toml` has no `[review]` table and `sj next` runs on a change whose only task is open and is `(no-scenario: docs)`
- **THEN** it prints the line `review: plan, per-task, final, 2 rounds`
- **AND** with `[review]` `plan = false`, it prints `review: per-task, final, 2 rounds`

#### Scenario: LOOP-107 [keep] Configured review settings
- **WHEN** `specjutsu.toml` has `[review]` with `plan = true`, `per_task = false` and `max_rounds = 3`, and `sj next --json` and `sj next` run
- **THEN** the text output has the line `review: plan, final, 3 rounds`, and the JSON has `"review": {"plan": true, "per_task": false, "final": true, "max_rounds": 3}`

#### Scenario: LOOP-144 A one-task change needs no final review
- **WHEN** `specjutsu.toml` has no `[review]` table and change `fix-typo` has one task, `- [ ] 1.1 Fix the message (AUTH-005)`, and `sj next fix-typo` and `sj next fix-typo --json` run
- **THEN** the text output has the line `review: plan, per-task, 2 rounds` and the JSON has `"final": false` under `review`
- **AND** with a second task added, `sj next fix-typo` prints `review: plan, per-task, final, 2 rounds`
- **AND** with one task again and `[review]` `per_task = false`, it prints `review: plan, final, 2 rounds`
- **AND** with no `[review]` table and the one task `- [ ] 1.1 Document UTF-8 output (no-scenario: docs)`, it prints `review: plan, per-task, final, 2 rounds`
