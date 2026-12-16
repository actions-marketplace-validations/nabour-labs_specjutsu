## ADDED Requirements

### Requirement: sj spec check warns when another open change edits the same requirement
`sj spec check <change>` SHALL print one warning for each requirement the change edits in place
(under `## MODIFIED Requirements`, `## REMOVED Requirements`, or as the `FROM:` name of a
`## RENAMED Requirements` entry) that another open change also edits in the same capability,
matching names case-insensitively. The warning SHALL name the other change and read
`overlap: <other> also edits <capability>: <name>; archive one first, then rebase the other's delta`.
It SHALL be a warning only: the exit code and the clean status are unchanged. Changes under
`changes/archive/` and `## ADDED Requirements` SHALL NOT count. When another open change's delta
files cannot be read, the check SHALL warn with a line naming that change and go on.

#### Scenario: SPEC-095 An overlapping open change is named
- **WHEN** `add-login` and `add-sso` both have `## MODIFIED Requirements` › `### Requirement: Login flow` in capability `auth`, and `sj spec check add-sso` runs with every scenario covered
- **THEN** the output has `overlap: add-login also edits auth: Login flow; archive one first, then rebase the other's delta` and the command exits 0

#### Scenario: SPEC-096 [keep] No overlap, no warning
- **WHEN** `add-login` edits `auth: Login flow`, `add-sso` edits `auth: Session expiry`, a change in `changes/archive/` edited `auth: Login flow`, and a third open change only ADDS `### Requirement: Login flow` under capability `billing`, and `sj spec check add-login` runs
- **THEN** the output has no line starting `overlap:`

#### Scenario: SPEC-097 Another change's unreadable delta doesn't fail the check
- **WHEN** open change `add-sso` has a `specs/auth/spec.md` that is not valid UTF-8, `add-login` is valid with every scenario covered, and `sj spec check add-login` runs
- **THEN** the output has a warning line containing `cannot check add-sso for overlapping edits` and the command exits 0
