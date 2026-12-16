## ADDED Requirements

### Requirement: sj verify reports scenario ID clashes as the gate does
`sj verify` SHALL report the gate's `id-taken` and `duplicate-id` failures as problems,
each followed by its fix line, and SHALL NOT print `verify: ok` while one remains.

#### Scenario: LOOP-108 sj verify reports an ID the base branch took
- **WHEN** a branch adds `MATH-002 Multiplies` in an open change and `main` added
  `MATH-002 Subtracts` after the fork, and `sj verify --base main` runs
- **THEN** it exits 1 with the line `id-taken MATH-002 (main: openspec/specs/math/spec.md:<line> Subtracts)`
- **AND** the next line starts with `        fix: renumber MATH-002 to MATH-003`
