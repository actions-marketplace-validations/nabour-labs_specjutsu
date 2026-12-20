## ADDED Requirements

### Requirement: sj ids rebase carries an approval over a renumber
When `sj ids rebase` renumbers a scenario of a change that has an `approval` file, it SHALL
rename that scenario's line in the approval to the new ID, keeping its hash and the
`approved` date, so the renumber alone does not make the change `spec-changed`. `--dry-run`
SHALL leave the approval untouched.

#### Scenario: IDS-061 A renumbered scenario stays approved
- **WHEN** change `mult` on `feature` is approved with `MATH-002 <hash>`, `main` took
  `MATH-002` after the fork, and `sj ids rebase --base main` renumbers it to `MATH-003`
- **THEN** the approval of `mult` holds `MATH-003 <the same hash>` and no `MATH-002` line,
  it lists `changes/mult/approval` among the changed files, and `sj verify` prints no
  `spec-changed` line for `mult`
