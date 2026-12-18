## Why

`list_edits` in `crates/sj-core/src/gate/test_drift.rs` asks whether a scenario's test or a
support file changed between two commits. For each pair it runs `git diff --name-only` and then
`git ls-tree` once for each of the two commits, only to keep the paths that are in the diff. It
does this for every commit after a scenario's code, so a long branch spawns two full-tree listings
per commit for information the diff already holds.

Size: small
Exempt: refactor — the same sets of paths come from `git diff --name-status`, so the warnings do not change; the GATE-158, GATE-162, GATE-164, GATE-166, GATE-167 and GATE-168 tests already cover them.

## What Changes

- `list_edits` reads which diff paths exist at each commit from `git diff --name-status` (an added path exists only at the later commit, a deleted one only at the earlier one) and no longer runs `git ls-tree`.

## Capabilities

### Modified Capabilities

None: behaviour is unchanged.

## Impact

- `crates/sj-core/src/gate/test_drift.rs` only.
