## ADDED Requirements

### Requirement: A small change is not asked for a design
While a change's `proposal.md` has a line that is exactly `Size: small`, `sj instructions` with
no artifact SHALL skip `design` when picking the first unwritten artifact, and SHALL count the
change as fully written without a design.md.

#### Scenario: LOOP-145 Instructions skip design for a small change
- **WHEN** change `fix-typo` has a written `proposal.md` containing the line `Size: small`, a written delta spec, a template-only `tasks.md` and no `design.md`
- **THEN** `sj instructions fix-typo` prints instructions for `tasks`
- **AND** once `tasks.md` is written, it prints `all artifacts written; run sj next fix-typo` and exits 0
- **AND** once the `Size: small` line is deleted, it prints instructions for `design`

#### Scenario: LOOP-146 A fresh small scaffold is asked for its proposal
- **WHEN** `sj spec new fix-typo --small` and `sj spec new fix-refund --small --bug` have just run and no file has been edited
- **THEN** `sj instructions fix-typo` and `sj instructions fix-refund` each print instructions for `proposal`

## MODIFIED Requirements

### Requirement: sj instructions tells an agent what to write next
`sj instructions <change> [<artifact>]` SHALL print, for one artifact of the change (`proposal`, `specs`, `design` or `tasks`): the resolved template path, the project context, the rules for that artifact, the next free ID for every prefix in use, the project language when one is set, and the command that checks the artifact. With no `<artifact>` it SHALL pick the first of `proposal`, `specs`, `design`, `tasks` that is missing or still identical to its template, skipping `design` for a small change (LOOP-145). `--json` SHALL print the same data with the keys `change`, `artifact`, `template`, `context`, `rules`, `next_ids`, `language` and `check`. It SHALL exit 2 for an unknown change or artifact.

#### Scenario: LOOP-012 Instructions pick the first unwritten artifact
- **WHEN** change `add-oauth-login` has a written `proposal.md`, an empty `specs/` and template-only `design.md` and `tasks.md`
- **THEN** `sj instructions add-oauth-login` prints instructions for `specs` and names `changes/add-oauth-login/specs/<capability>/spec.md` as the file to write

#### Scenario: LOOP-013 JSON instructions carry every field
- **WHEN** `sj instructions add-oauth-login design --json` runs
- **THEN** it prints one JSON object with `change` = `add-oauth-login`, `artifact` = `design`, and the keys `template`, `context`, `rules`, `next_ids`, `language` and `check`, with `language` null when none is set

#### Scenario: LOOP-014 Instructions name the next free IDs
- **WHEN** AUTH-001…AUTH-004 exist in `specs/` and the open change `add-sso` adds AUTH-005
- **THEN** `sj instructions add-oauth-login specs` lists `next AUTH-006`

#### Scenario: LOOP-015 Instructions include only the artifact's own rules
- **WHEN** `principles.md` has `### tasks` and `### design` sections under `## Rules`
- **THEN** `sj instructions add-oauth-login tasks` prints the `tasks` rules and not the `design` rules

#### Scenario: LOOP-016 Each artifact names its check
- **WHEN** `sj instructions add-oauth-login <artifact>` runs for `specs`, then `tasks`
- **THEN** the check is `sj spec validate add-oauth-login` for `specs` and `sj spec check add-oauth-login` for `tasks`

#### Scenario: LOOP-017 Unknown change or artifact is an error
- **WHEN** `sj instructions no-such-change` runs, or `sj instructions add-oauth-login readme` runs
- **THEN** it prints nothing to stdout and exits 2, naming the unknown change or listing the four artifacts

#### Scenario: LOOP-018 A fully written change points to the loop
- **WHEN** all four artifacts of `add-oauth-login` are written and `sj instructions add-oauth-login` runs with no artifact
- **THEN** it prints `all artifacts written; run sj next add-oauth-login` and exits 0

#### Scenario: LOOP-019 Instructions carry the project language
- **WHEN** `specjutsu.toml` sets `language = "fr"`
- **THEN** `sj instructions add-oauth-login proposal` says to write prose in `fr` and to keep `### Requirement:`, `#### Scenario:`, `WHEN`, `THEN`, `SHALL`, `MUST` and the delta section headers in English

### Requirement: sj next prints the review settings
`sj next` SHALL print, after the scenarios and before the `principles` line, one line
`review: <parts>` joining with `, ` the parts that apply, in this order: `plan` when
`[review] plan` is true, `per-task` when `per_task` is true, `final` when `final` is true unless `per_task` is true and the change's
`tasks.md` has exactly one task, checked or not, which names a scenario (LOOP-144), and
`<max_rounds> rounds`. `sj next --json` SHALL have a `review` object with `plan`, `per_task`,
`final` and `max_rounds`.

#### Scenario: LOOP-106 Default review settings
- **WHEN** `specjutsu.toml` has no `[review]` table and `sj next` runs on a change with an open task
- **THEN** it prints the line `review: per-task, final, 3 rounds`

#### Scenario: LOOP-107 Configured review settings
- **WHEN** `specjutsu.toml` has `[review]` with `plan = true`, `per_task = false` and `max_rounds = 2`, and `sj next --json` and `sj next` run
- **THEN** the text output has the line `review: plan, final, 2 rounds`, and the JSON has `"review": {"plan": true, "per_task": false, "final": true, "max_rounds": 2}`

#### Scenario: LOOP-144 A one-task change needs no final review
- **WHEN** `specjutsu.toml` has no `[review]` table and change `fix-typo` has one task, `- [ ] 1.1 Fix the message (AUTH-005)`, and `sj next fix-typo` and `sj next fix-typo --json` run
- **THEN** the text output has the line `review: per-task, 3 rounds` and the JSON has `"final": false` under `review`
- **AND** with a second task added, `sj next fix-typo` prints `review: per-task, final, 3 rounds`
- **AND** with one task again and `[review]` `per_task = false`, it prints `review: final, 3 rounds`
- **AND** with no `[review]` table and the one task `- [ ] 1.1 Document UTF-8 output (no-scenario: docs)`, it prints `review: per-task, final, 3 rounds`
