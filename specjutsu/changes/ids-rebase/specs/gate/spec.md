## MODIFIED Requirements

### Requirement: Scenario IDs a branch adds are free on the base branch
The gate SHALL fail when the branch adds a scenario ID that the base branch's tip uses for
a different scenario, or that the head tree uses twice, and SHALL name the next free ID.
The fix line SHALL name `sj ids rebase --base <base>`, with `<base>` as given to `--base`. When
several IDs of one prefix clash, their fix lines SHALL name distinct IDs, in the order of the
clashing IDs, the same ones `sj ids rebase` gives them.

#### Scenario: GATE-099 An ID the base branch took after the fork fails the gate
- **WHEN** `main` and branch `feature` fork with `MATH-001` in `specs/math/spec.md`, `main`
  then adds `MATH-002 Subtracts` to that file, `feature` adds `MATH-002 Multiplies` in an
  open change, and `sj gate --base main` runs on `feature`
- **THEN** it fails with `id-taken MATH-002 (main: openspec/specs/math/spec.md:<line> Subtracts)`
- **AND** the fix line reads `renumber MATH-002 to MATH-003: run sj ids rebase --base main`

#### Scenario: GATE-100 An ID an open change on the base branch took fails the gate
- **WHEN** after the fork `main` adds an open change `sub` with `MATH-002 Subtracts`, and
  `feature` adds `MATH-002 Multiplies` in its own open change
- **THEN** `sj gate --base main` fails with
  `id-taken MATH-002 (main: openspec/changes/sub/specs/math/spec.md:<line> Subtracts)`

#### Scenario: GATE-101 A duplicate ID at head fails the gate
- **WHEN** `feature` adds `MATH-002 Multiplies` in an open change, merges `main`, which has
  `MATH-002 Subtracts` in `specs/`, and `sj gate --base main` runs
- **THEN** it fails with
  `duplicate-id MATH-002 (openspec/specs/math/spec.md:<line> and openspec/changes/mult/specs/math/spec.md:<line>)`
- **AND** the fix line names `MATH-003`

#### Scenario: GATE-102 The same scenario on both sides is not a clash
- **WHEN** `feature` adds `MATH-002 Subtracts` with the same steps that `main` added after the fork
- **THEN** `sj gate --base main` reports no `id-taken` or `duplicate-id` failure

#### Scenario: GATE-103 The next free ID counts both sides and their archives
- **WHEN** the clash is on `MATH-002`, the branch also has `MATH-004`, and `main`'s archive
  has `MATH-006`
- **THEN** the fix line names `MATH-007`

#### Scenario: GATE-179 Several clashes are named distinct IDs
- **WHEN** `main` has `MATH-001` to `MATH-003` after the fork, `feature` adds `MATH-002 Multiplies`
  and `MATH-003 Divides` with other text, and `sj gate --base main` runs on `feature`
- **THEN** the fix line under `id-taken MATH-002` names `MATH-004` and the one under
  `id-taken MATH-003` names `MATH-005`
