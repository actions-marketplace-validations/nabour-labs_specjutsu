## ADDED Requirements

### Requirement: The gate checks the approval of each change the branch carries
`sj gate --base <base>` SHALL apply `sj verify`'s approval check, with the same lines, kinds and
mode rules, to every change open at head and to every change in `changes/archive/` at head that
is not there at base, comparing an archived change's delta specs with the `approval` file in its
archive folder. When base already has an `approval` file for a change and head's differs from
it, the gate SHALL print the info line `re-approved <change>: <differences>` listing what the
head approval changed against the base approval; it SHALL NOT fail on it.

#### Scenario: GATE-190 A scenario edited after approval fails the gate
- **WHEN** mode is `guided`, branch `feature` commits change `add-oauth-login` with an approval
  holding AUTH-006, a later commit edits AUTH-006's THEN step, and `sj gate --base main` runs
- **THEN** it fails with `spec-changed add-oauth-login: modified AUTH-006` and the fix line
  `ask the user to approve the new text, then run sj spec approve add-oauth-login`

#### Scenario: GATE-191 A change archived on the branch is still checked
- **WHEN** the branch of GATE-190 runs `sj spec archive add-oauth-login`, which moves the change
  and its approval to `changes/archive/2026-12-19-add-oauth-login/`, and `sj gate --base main` runs
- **THEN** it still fails with `spec-changed add-oauth-login: modified AUTH-006`

#### Scenario: GATE-192 An unapproved change fails the gate only in strict mode
- **WHEN** branch `feature` adds open change `add-oauth-login` with no approval, every other rule
  passes, and `sj gate --base main` runs once in mode `guided` and once in mode `strict`
- **THEN** in `guided` it prints no line containing `unapproved` and passes
- **AND** in `strict` it fails with `unapproved add-oauth-login (run sj spec approve
  add-oauth-login once the user agrees)`

#### Scenario: GATE-193 A re-approval on the branch is shown to reviewers
- **WHEN** `main` has open change `add-oauth-login` approved with AUTH-005 and AUTH-006, branch
  `feature` edits AUTH-006 and runs `sj spec approve add-oauth-login`, and `sj gate --base main` runs
- **THEN** it passes and prints the info line `re-approved add-oauth-login: modified AUTH-006`
