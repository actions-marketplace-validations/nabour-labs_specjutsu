## Why

The `sj ids rebase` review (archived in `2026-12-19-ids-rebase`) left a few gaps. The command
refuses a merge, rebase or cherry-pick in progress, but not a `git revert`, whose half-applied
scenarios would look like the branch's own, and it calls a stopped `git am` "a rebase". The
cherry-pick refusal has no test. The ledger carries a cargo test's records over by `::<name>`
with any module path in front, so a same-named test in another Rust module linked to the same old
ID moves too. Two small inconsistencies remain: `ids::clash` borrows spec-root helpers from `gate`
while `gate` calls `ids::clash`, and sj-finish writes both `origin/<default branch>` and
`origin/<default>`.

## What Changes

- `sj ids rebase` refuses a revert in progress (`REVERT_HEAD`) and names a stopped `git am` as such.
- The `sj hook git pre-commit` replay skip also covers a revert in progress.
- A test for the cherry-pick refusal.
- The ledger's cargo module-path match is tied to the moved test's file: the record's prefix must
  start with the file's module path (`tests/it/mult.rs` → `mult`, `src/a/b.rs` → `a::b`).
- `base_spec_root` and `under_root` move from `gate` into `spec`.
- sj-finish and its subagent say `origin/<default>` throughout.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ids`: rebase refusals.
- `adapters`: pre-commit replay skip.
- `ledger`: renumber matching.
- `skills`: sj-finish wording.

## Impact

`crates/sj-core/src/ids/rebase.rs`, `ids/clash.rs`, `gate.rs`, `spec.rs`, `ledger.rs`,
`crates/sj-cli/src/main.rs`, the sj-finish skill and agent assets, tests in `crates/sj-cli/tests/it/`
and `crates/sj-adapters/tests/skills.rs`, README, `site/manual.html`, CHANGELOG.
