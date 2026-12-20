## ADDED Requirements

### Requirement: The edit hook guards an approved change's specs
The pre-edit hook SHALL allow, with the warning
`<change> is approved; changing its scenarios needs the user's approval again (sj spec approve <change>)`,
an edit to a file under `<spec_root>/changes/<change>/specs/` when that change has an `approval`
file, in every mode. When the active change's specs differ from its approval, the hook SHALL
hold source edits with the reason
`specs changed since approval: <differences>; ask the user, then sj spec approve <change>`:
a block in `guided` and `strict`, a warning in `advisory`. An unreadable approval file SHALL
count as differing, with `approval line <n> unreadable` as its difference. Changes with `Size: small` or
`Kind: bug` SHALL be skipped.

#### Scenario: ADAPT-122 Editing an approved delta spec warns
- **WHEN** mode is `guided`, change `add-oauth-login` has an `approval` file, and the agent
  edits `specjutsu/changes/add-oauth-login/specs/auth/spec.md`
- **THEN** the hook exits 0 and its `additionalContext` has
  `specjutsu: add-oauth-login is approved; changing its scenarios needs the user's approval again (sj spec approve add-oauth-login)`

#### Scenario: ADAPT-123 Source edits are held while the specs differ from the approval
- **WHEN** mode is `guided`, the active change `add-oauth-login` has a red run for every scenario
  of its active task, AUTH-006 was edited after approval, and the agent edits `src/auth.rs`
- **THEN** the hook blocks the edit with
  `specs changed since approval: modified AUTH-006; ask the user, then sj spec approve add-oauth-login`
- **AND** in mode `advisory` the same edit is allowed with that line as a warning

#### Scenario: ADAPT-124 An unreadable approval holds source edits too
- **WHEN** mode is `guided`, the active change `add-oauth-login` has a red run for every scenario
  of its active task, line 3 of its `approval` file is `not a valid line`, and the agent edits
  `src/auth.rs`
- **THEN** the hook blocks the edit with
  `specs changed since approval: approval line 3 unreadable; ask the user, then sj spec approve add-oauth-login`
