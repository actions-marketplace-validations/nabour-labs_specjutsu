## ADDED Requirements

### Requirement: sj spec approve records the scenarios the user agreed to
`sj spec approve <change>` SHALL write `<spec_root>/changes/<change>/approval`: a first line
`# specjutsu approval: written by sj spec approve, do not edit`, a line `approved <YYYY-MM-DD>`
with the UTC date, then one line `<ID> <hash>` per scenario in the change's delta specs, sorted
by ID, and one line `removed <capability>: <requirement name>` per REMOVED requirement. The hash
SHALL be the 16 lowercase hex digits of the FNV-1a 64-bit hash of the scenario's normalised text
as the gate fingerprints it (heading name and step lines, whitespace-collapsed, blank lines
dropped), so it is the same on every platform. It SHALL print
`approved <change>: <n> scenarios` and exit 0.

#### Scenario: SPEC-110 Approve writes one line per scenario
- **WHEN** change `add-oauth-login` has delta scenarios AUTH-006 and AUTH-005 in
  `specs/auth/spec.md`, passes `sj spec validate` and `sj spec check`, and the user runs
  `sj spec approve add-oauth-login` on 2026-12-19
- **THEN** `changes/add-oauth-login/approval` holds the header line, `approved 2026-12-19`,
  `AUTH-005 <16 hex digits>` and `AUTH-006 <16 hex digits>` in that order, and the command
  prints `approved add-oauth-login: 2 scenarios` and exits 0

#### Scenario: SPEC-111 A removed requirement is part of the approval
- **WHEN** change `drop-sms` has `## REMOVED Requirements` with `### Requirement: SMS login`
  in `specs/auth/spec.md` and no other scenario, and `sj spec approve drop-sms` runs
- **THEN** the approval holds the line `removed auth: SMS login` and the command prints
  `approved drop-sms: 0 scenarios`

#### Scenario: SPEC-112 Line endings and spacing do not change a scenario's hash
- **FOR ALL** scenario texts and rewrites of them that only change line endings (LF or CRLF),
  runs of spaces, or blank lines between steps
- **WHEN** the approval is computed for the original and for the rewrite
- **THEN** both give the same hash for every scenario

### Requirement: sj spec approve refuses a change that is not ready
`sj spec approve <change>` SHALL exit 1 and write nothing when the change does not exist, when
`sj spec validate` reports an error for it, or when `sj spec check` reports a `clarify` line
for it, and SHALL print `cannot approve <change>: <reason>` with the fix.

#### Scenario: SPEC-113 An open question blocks approval
- **WHEN** change `add-oauth-login` has one `[NEEDS CLARIFICATION: …]` marker in a delta spec
  and `sj spec approve add-oauth-login` runs
- **THEN** it prints `cannot approve add-oauth-login: 1 open question (resolve it with sj-clarify)`,
  exits 1, and no `approval` file exists

#### Scenario: SPEC-115 A change that fails validation cannot be approved
- **WHEN** change `drop-sms` has a REMOVED requirement `SMS login` with no `**Reason**` line,
  so `sj spec validate drop-sms` reports an error, and `sj spec approve drop-sms` runs
- **THEN** it prints a line starting `cannot approve drop-sms: ` that names the validate error
  and `sj spec validate drop-sms`, exits 1, and no `approval` file exists

#### Scenario: SPEC-116 An unknown change cannot be approved
- **WHEN** there is no open change `nope` and `sj spec approve nope` runs
- **THEN** it prints `cannot approve nope: no open change nope (sj spec list shows open changes)`
  and exits 1

### Requirement: sj spec approve finds a change archived on the branch
When no open change is named `<change>`, `sj spec approve <change>` SHALL approve the newest
folder `changes/archive/<YYYY-MM-DD>-<change>/`, the one the gate checks, writing its
`approval` file the same way, so the gate's fix line for an archived change can be followed.

#### Scenario: SPEC-117 An archived change can be approved again
- **WHEN** change `add-oauth-login` is archived as `changes/archive/2026-12-19-add-oauth-login/`
  with an approval whose AUTH-006 hash no longer matches its delta spec, and
  `sj spec approve add-oauth-login` runs
- **THEN** it prints `modified AUTH-006` and `approved add-oauth-login: 2 scenarios`, exits 0,
  and `changes/archive/2026-12-19-add-oauth-login/approval` holds AUTH-006's new hash

### Requirement: Approving again lists what changed
When the change already has an approval, `sj spec approve <change>` SHALL print, before the
`approved` line, one line per difference from the old approval as the gate classifies it:
`modified <ID>`, `added <ID>` or `removed <ID>` (then `removed <capability>: <requirement>` and
`restored <capability>: <requirement>`, as `sj verify` reports them),
modified, then added, then removed, each in ID order, then replace the file.

#### Scenario: SPEC-114 Re-approval shows the changed IDs
- **WHEN** the approval of `add-oauth-login` holds AUTH-005 and AUTH-006, AUTH-006's THEN step
  has since been edited and AUTH-007 added, and `sj spec approve add-oauth-login` runs
- **THEN** it prints `modified AUTH-006`, then `added AUTH-007`, then
  `approved add-oauth-login: 3 scenarios`, and the approval holds the new hash of AUTH-006
