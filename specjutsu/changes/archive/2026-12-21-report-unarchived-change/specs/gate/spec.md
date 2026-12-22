## ADDED Requirements

### Requirement: The gate reports a change the branch finished but did not archive
A change is finished when its `tasks.md` has at least one task and every task is checked. For each
change open at head that is finished there and was not already finished, under the same name, in an
open change folder of the merge base's own spec root, `sj gate --base <base>` SHALL report
`unarchived <change> (<n>/<n> tasks done)`, followed by the line
`        fix: once the final review approves, run sj spec archive <change>`. It SHALL be a failure in
mode `guided` and `strict` and a warning in `advisory`. With `[gate] unarchived = "warn"` it SHALL be a
warning in every mode. Changes marked `Size: small` or `Kind: bug` SHALL be reported too.

#### Scenario: GATE-194 A finished change left open fails the gate
- **WHEN** branch `feature` adds change `add-login` with 2 of 2 tasks checked, every other rule
  passes, and `sj gate --base main` runs once in mode `guided` and once in mode `strict`
- **THEN** both runs exit 1 and print `fail    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run sj spec archive add-login`
- **AND** after `sj spec archive add-login` is run and committed, the gate prints no line
  containing `unarchived` and exits 0

#### Scenario: GATE-195 Advisory mode and the setting make it a warning
- **WHEN** the branch of GATE-194 runs `sj gate --base main` once in mode `advisory`, and once in
  mode `strict` with `[gate] unarchived = "warn"` in `specjutsu.toml`
- **THEN** both runs exit 0 and print `warn    unarchived add-login (2/2 tasks done)` followed by
  `        fix: once the final review approves, run sj spec archive add-login`

#### Scenario: GATE-196 Only the branch that finishes a change is told to archive it
- **WHEN** `main` holds open change `old-search` with 2 of 2 tasks checked and open change
  `add-login` with 1 of 2 checked, branch `feature` checks the last task of `add-login`, and
  `sj gate --base main` runs in mode `guided`
- **THEN** it exits 1 with `fail    unarchived add-login (2/2 tasks done)`, and no line names
  `old-search`

#### Scenario: GATE-197 A change with an open task or no tasks is not finished
- **WHEN** branch `feature` adds change `add-login` with 1 of 2 tasks checked, change `add-logout`
  with no `tasks.md`, and change `fix-rounding`, marked `Kind: bug`, with 1 of 1 checked, and
  `sj gate --base main` runs in mode `guided`
- **THEN** the only line containing `unarchived` is
  `fail    unarchived fix-rounding (1/1 tasks done)`
