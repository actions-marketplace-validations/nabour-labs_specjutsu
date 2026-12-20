## ADDED Requirements

### Requirement: sj ids reserve holds scenario numbers for a change
`sj ids reserve <change> <PREFIX> <n>` SHALL reserve the next `n` free numbers of `<PREFIX>` for
`<change>` in `.specjutsu/ids.json` of the main worktree (the first entry of `git worktree list`),
and print `reserved <PREFIX>-<first>..<last> for <change>`. A number is free when no scenario in
any worktree's specs or open changes uses it and no reservation holds it. Concurrent runs MUST NOT
hand out the same number. `n` MUST be between 1 and 100.

#### Scenario: IDS-049 Reserve the next numbers
- **WHEN** specs hold AUTH-001..AUTH-004, no reservation exists, and `sj ids reserve add-login AUTH 3` runs
- **THEN** it prints `reserved AUTH-005..007 for add-login`, exits 0, and `.specjutsu/ids.json` holds AUTH 5..7 for `add-login`

#### Scenario: IDS-050 A second reservation continues after the first
- **WHEN** `add-login` holds AUTH-005..007 and `sj ids reserve add-logout AUTH 2` runs
- **THEN** it prints `reserved AUTH-008..009 for add-logout`

#### Scenario: IDS-051 Reservations are shared by every worktree
- **WHEN** `add-login` reserved AUTH-005..007 from the main worktree and `sj ids reserve add-logout AUTH 1` runs in a linked worktree
- **THEN** it prints `reserved AUTH-008..008 for add-logout`, and the reservation is written to the main worktree's `.specjutsu/ids.json`, not the linked worktree's

#### Scenario: IDS-052 Parallel reservations never share a number
- **FOR ALL** sets of 2 to 8 `sj ids reserve` runs for different changes started at the same time
- **WHEN** they all finish
- **THEN** no number is reserved twice and every run that exits 0 printed the range it holds

### Requirement: Next IDs count every worktree and every reservation
The next free ID that `sj spec new` and `sj instructions` print for a prefix SHALL be one more than
the highest number used by a scenario in any worktree's specs or open changes, or held by any
reservation. For a change that holds a reservation, `sj spec new` and `sj instructions` SHALL offer
its lowest unused reserved number instead, marked `(reserved)`.

#### Scenario: IDS-053 Another worktree's open change moves the next ID
- **WHEN** the main worktree's specs hold AUTH-001..004 and a linked worktree's open change `add-login` holds AUTH-005..006
- **THEN** `sj spec new add-logout` in the main worktree prints `next AUTH-007`

#### Scenario: IDS-054 A change's own reservation is offered first
- **WHEN** `add-login` holds AUTH-005..007, its delta spec already uses AUTH-005, and `add-logout` holds AUTH-008..009
- **THEN** `sj instructions add-login specs` prints `next AUTH-006 (reserved)`, and `sj instructions add-other specs` prints `next AUTH-010`

#### Scenario: IDS-047 A change reserved before it exists is offered its own IDs
- **WHEN** the specs hold AUTH-001..004, `add-login` holds AUTH-005..007 and no change folder `add-login` exists yet
- **THEN** `sj spec new add-login` prints `next AUTH-005 (reserved)`

### Requirement: Reservations are released when a change is done
`sj ids release <change>` SHALL drop every reservation of `<change>` and print
`released <n> reserved IDs for <change>`. `sj spec archive <change>` SHALL do the same. IDs already
written into specs stay used. When the release fails after an archive, the archive SHALL still
succeed, with a warning naming the change and the `sj ids release` command to run.

#### Scenario: IDS-055 Release drops a change's reservations
- **WHEN** `add-login` holds AUTH-005..007 and `sj ids release add-login` runs
- **THEN** it prints `released 3 reserved IDs for add-login` and the next free AUTH number is 5 again when no spec uses 5..7

#### Scenario: IDS-056 Archiving releases the unused reservations
- **WHEN** `add-login` holds AUTH-005..007, its specs use AUTH-005..006, and `sj spec archive add-login` runs
- **THEN** `.specjutsu/ids.json` holds nothing for `add-login` and the next free AUTH number is 7

#### Scenario: IDS-048 A failed release doesn't fail the archive
- **WHEN** `.specjutsu/ids.json` is not valid JSON and `sj spec archive add-login` runs on a change whose tasks are all done
- **THEN** it exits 0, the change is in `changes/archive/`, and stderr has `could not release reserved IDs for add-login` and `sj ids release add-login`

### Requirement: The local folder is never committed
The first time sj writes to `.specjutsu/` of a repository it SHALL create `.specjutsu/.gitignore`
holding `*`, and it SHALL leave an existing `.specjutsu/.gitignore` as it is.

#### Scenario: IDS-057 The local folder ignores itself
- **WHEN** a repository has no `.specjutsu/` folder and `sj ids reserve add-login AUTH 1` runs
- **THEN** `.specjutsu/.gitignore` holds `*` and `git status --porcelain` prints nothing for `.specjutsu/`
