## ADDED Requirements

### Requirement: sj verify checks each open change against its approval
For each open change it checks, `sj verify` SHALL compare the change's delta-spec scenarios and
REMOVED requirements with its `approval` file using the gate's classification. When they
differ it SHALL report `spec-changed <change>: <differences>`, the differences as
`modified <ID>`, `added <ID>` and `removed <ID>` joined by `, `, modified, then added, then removed, each in ID order,
then `removed <capability>: <name>` for a REMOVED requirement the approval lacks and
`restored <capability>: <name>` for one the approval holds that the change no longer removes, with the fix line
`        fix: ask the user to approve the new text, then run sj spec approve <change>`.
A change with no `approval` file SHALL be reported as
`unapproved <change> (run sj spec approve <change> once the user agrees)`. An `approval` line
that is neither the header, the `approved` line, `<ID> <16 hex digits>` nor
`removed <capability>: <name>` SHALL be reported as `spec-changed <change>: approval line <n>
unreadable`. In mode `guided` and `strict` `spec-changed` SHALL be a problem; in `advisory` a
warning. `unapproved` SHALL be a problem in `strict`, and nothing SHALL be printed for it in `guided` or
`advisory`. Changes whose
proposal has `Size: small` or `Kind: bug` SHALL be skipped. `sj verify --json` SHALL give each
problem or warning kind `spec-changed` or `unapproved`, the change name and the IDs.

#### Scenario: LOOP-205 A scenario edited after approval fails verify
- **WHEN** mode is `guided`, change `add-oauth-login` was approved with AUTH-005 and AUTH-006,
  AUTH-006's THEN step was then edited from `is 200` to `is 2xx`, and `sj verify` runs
- **THEN** it prints `spec-changed add-oauth-login: modified AUTH-006` followed by
  `        fix: ask the user to approve the new text, then run sj spec approve add-oauth-login`,
  and exits 1
- **AND** `sj verify --json` has a problem of kind `spec-changed` with change
  `add-oauth-login` and ids `["AUTH-006"]`

#### Scenario: LOOP-206 Added and removed scenarios count as changes
- **WHEN** mode is `strict`, the approval of `add-oauth-login` holds AUTH-005 and AUTH-006, and
  the delta spec now has AUTH-006 and AUTH-007 with AUTH-006 unchanged
- **THEN** `sj verify` prints `spec-changed add-oauth-login: added AUTH-007, removed AUTH-005`
  and exits 1

#### Scenario: LOOP-213 Withdrawing an approved removal counts as a change
- **WHEN** change `add-oauth-login` was approved with `removed auth: SMS login`, its REMOVED
  requirement `SMS login` is then deleted from the delta spec, and `sj verify` runs in mode `guided`
- **THEN** it prints `spec-changed add-oauth-login: restored auth: SMS login` and exits 1

#### Scenario: LOOP-207 A change with no approval follows the mode
- **WHEN** change `add-oauth-login` has no `approval` file, every other check passes, and
  `sj verify` runs once in mode `guided` and once in mode `strict`
- **THEN** in `guided` it prints no line containing `unapproved` and prints `verify: ok`, and
  exits 0
- **AND** in `strict` it prints the problem
  `unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)` and
  exits 1

#### Scenario: LOOP-208 Advisory mode only warns about a changed spec
- **WHEN** mode is `advisory` and the change of LOOP-205 runs `sj verify` with every other
  check passing
- **THEN** it prints the `spec-changed add-oauth-login: modified AUTH-006` line as a warning and
  `verify: ok`, and exits 0

#### Scenario: LOOP-209 Small and bug changes skip the approval check
- **WHEN** mode is `strict`, open change `fix-rounding` has `Kind: bug` and open change
  `tweak-help` has `Size: small`, neither has an `approval` file, and `sj verify` runs
- **THEN** it prints no `unapproved` or `spec-changed` line for either change
- **AND** it prints `unapproved add-oauth-login (run sj spec approve add-oauth-login once the user agrees)`
  for a third open change `add-oauth-login` in the same project that has neither marker nor approval

#### Scenario: LOOP-210 A hand-edited approval file is reported
- **WHEN** mode is `guided` and line 4 of the approval of `add-oauth-login` reads
  `AUTH-005 looks fine`
- **THEN** `sj verify` prints `spec-changed add-oauth-login: approval line 4 unreadable` with
  the approve fix line, and exits 1

### Requirement: sj status and sj next show the approval
`sj status` SHALL add one line `  approval: unapproved` or
`  approval: changed (<differences>)` to a change's block when that applies, within its 10
lines, and nothing when the approval matches or the change is skipped. `sj status --json`
SHALL give each change an `approval` field: `approved`, `unapproved`, `changed` or `skipped`. An unreadable approval file SHALL show as `changed`, with
`approval line <n> unreadable` as its difference.
`sj next` SHALL print as its first line, when the active change's specs differ from its approval,
`⚠ specs changed since approval: <differences> (ask the user, then sj spec approve <change>)`.

#### Scenario: LOOP-211 Status shows a changed approval
- **WHEN** the change of LOOP-205 runs `sj status add-oauth-login` and `sj status --json`
- **THEN** the text has the line `  approval: changed (modified AUTH-006)` and at most 10 lines,
  and the JSON change has `"approval": "changed"`

#### Scenario: LOOP-212 Next warns before the task when the specs changed
- **WHEN** the change of LOOP-205 is active and `sj next` runs
- **THEN** its first line is
  `⚠ specs changed since approval: modified AUTH-006 (ask the user, then sj spec approve add-oauth-login)`
  and the task line follows
