## ADDED Requirements

### Requirement: sj status --worktrees shows every worktree's open changes
`sj status --worktrees` SHALL list each worktree that `git worktree list --porcelain` reports
for the repository, the current one marked, with its path and branch, then the status line of
each open change in that worktree (name, checked and total tasks, scenario evidence, next task),
read from that worktree's spec root and `.specjutsu/ledger/`, or `no open changes`. A worktree
whose folder no longer exists SHALL be shown as `missing (git worktree prune removes it)` and
SHALL NOT make the command fail. `sj status --worktrees --json` SHALL print the same data as one
JSON object with a `worktrees` array.

#### Scenario: LOOP-180 Each worktree shows its own changes and ledger
- **WHEN** the main checkout on `main` has no open change, worktree `../app-a` on `spec/a` has change `a` with 2 of 4 tasks checked and one proven scenario in its own ledger, and worktree `../app-b` on `spec/b` has change `b` with 0 of 3 tasks checked, and the user runs `sj status --worktrees` in the main checkout
- **THEN** it prints a block for `main` with `no open changes`, a block for `../app-a` (`spec/a`) with `a 2/4 tasks` and `1 proven`, and a block for `../app-b` (`spec/b`) with `b 0/3 tasks`, and exits 0

#### Scenario: LOOP-181 A worktree whose folder is gone is reported
- **WHEN** git still lists worktree `../app-c` on `spec/c` but its folder was deleted
- **THEN** `sj status --worktrees` shows `../app-c` (`spec/c`) as `missing (git worktree prune removes it)`, still shows the other worktrees, and exits 0

#### Scenario: LOOP-182 JSON lists the worktrees
- **WHEN** the user runs `sj status --worktrees --json` in the setup of LOOP-180
- **THEN** stdout is one JSON object whose `worktrees` array has three objects, each with `path`, `branch`, `current`, `missing` and `changes`, where `changes` holds the same objects as `sj status --json` for that worktree

### Requirement: sj status --worktrees names overlapping files between parallel changes
`sj status --worktrees` SHALL compare the `Files:` globs of the open changes' `tasks.md` across
different worktrees, and print one `overlap <change> <change>: <glob> ~ <glob>` line for each
pair of globs that can match the same path, once per pair even when a glob repeats across task
groups. The same change open in two worktrees (a branch stacked on another) SHALL NOT be
compared with itself. Two globs SHALL be taken to overlap when the part of
one before its first `*`, `?` or `[` is a prefix of the other's, or the reverse. A change with no
`Files:` line SHALL be named in one `no Files: line in <change>` line, since its reach is unknown.
The JSON SHALL have an `overlaps` array with `changes` and `globs` per pair.

#### Scenario: LOOP-183 Overlapping globs in two worktrees are named
- **WHEN** change `a` in `../app-a` has `Files: crates/sj-core/src/gain.rs, README.md`, change `b` in `../app-b` has `Files: crates/sj-core/src/**`, and change `c` in `../app-c` has `Files: site/**`
- **THEN** `sj status --worktrees` prints `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` and no overlap line naming `c`

#### Scenario: LOOP-185 No repeated lines and no change against itself
- **WHEN** change `a` is open in both `../app-a` and `../app-s` (a branch stacked on `spec/a`), its `tasks.md` lists `crates/sj-core/src/gain.rs` in two task groups, and change `b` in `../app-b` has `Files: crates/sj-core/src/**`
- **THEN** `sj status --worktrees` prints no `overlap a a:` line, and the line `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` appears once for each worktree holding `a`, never twice for the same worktree

#### Scenario: LOOP-186 JSON lists the overlaps
- **WHEN** the user runs `sj status --worktrees --json` in the setup of LOOP-183
- **THEN** the object has an `overlaps` array with one entry whose `changes` is `["a", "b"]` and whose `globs` is `["crates/sj-core/src/gain.rs", "crates/sj-core/src/**"]`

#### Scenario: LOOP-184 A change without a Files line is named
- **WHEN** change `d` in `../app-d` has a `tasks.md` with no `Files:` line
- **THEN** `sj status --worktrees` prints `no Files: line in d`
