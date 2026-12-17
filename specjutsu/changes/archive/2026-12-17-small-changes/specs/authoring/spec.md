## ADDED Requirements

### Requirement: sj spec new can scaffold a small change
`sj spec new <change> --small` SHALL create the change folder with `proposal.md`, `tasks.md` and
an empty `specs/` directory, and no `design.md`. The `proposal.md` SHALL be the one
`sj spec new` would otherwise write, from the same template or the bug-fix scaffold, with the
line `Size: small` added.

#### Scenario: SPEC-103 A small change is scaffolded without a design
- **WHEN** `sj spec new fix-typo --small` runs and AUTH-001…AUTH-004 exist
- **THEN** `changes/fix-typo/` holds `proposal.md`, `tasks.md` and `specs/` and no `design.md`, `proposal.md` has exactly one line `Size: small`, and the output has `next AUTH-005` and it exits 0

#### Scenario: SPEC-104 A small bug fix keeps the bug scaffold
- **WHEN** `sj spec new fix-refund-rounding --small --bug` runs
- **THEN** `proposal.md` has the headings of the `--bug` scaffold, the line `Kind: bug` and the line `Size: small`, and there is no `design.md`

## MODIFIED Requirements

### Requirement: sj spec new scaffolds a change
`sj spec new <change>` SHALL create `<spec_root>/changes/<change>/` with `proposal.md`, `design.md`, `tasks.md` and an empty `specs/` directory, each from a template; with `--small` it creates no `design.md` (SPEC-103). `<change>` MUST be kebab-case. It SHALL refuse an existing change name, and print the created path and the next free ID for every prefix in use.

#### Scenario: SPEC-001 A new change is scaffolded
- **WHEN** `sj spec new add-oauth-login` runs and AUTH-001…AUTH-004 exist
- **THEN** the change folder holds the three templates and `specs/`, and the output names the folder and `next AUTH-005`

#### Scenario: SPEC-002 Bad or duplicate names are refused
- **WHEN** `sj spec new Add_OAuth` runs, or `sj spec new add-oauth-login` runs a second time
- **THEN** nothing is created and it exits 2 with the reason
