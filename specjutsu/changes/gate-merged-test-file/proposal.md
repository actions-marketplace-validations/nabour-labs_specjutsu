## Why

The test-drift check replays a scenario's tests as its last `test(<ID>)` commit left them, on
head's code. When the red commit added its test to a file that already held other tests, and the
base branch later changed that same file (with the code it calls) and was merged in, the replay
restores the whole file from the red commit. The base's edits to the file are lost, the old file
no longer compiles against head's code, and the gate fails with `test-changed`. The README
promises that "files that changed because you merged the base branch in don't count", but the
check (GATE-163) only honoured that for a file that is exactly as the base has it. PR #189 hit
this: #188 changed a tuple in `crates/sj-adapters/tests/skills.rs`, the branch's red commit had
added SKILL-064's test to the same file, and an empty `test(SKILL-064)` commit was the only way
through.

Kind: bug

Size: small

## Current Behaviour

A branch's `test(TXT-002): red` adds a test to `tests/slug.rs`, which also holds a test calling
`demo::old_name()`. Main renames `old_name` to `new_name` in the code and in `tests/slug.rs`, and is
merged into the branch cleanly. `sj gate --base main` exits 1 with
`fail    test-changed TXT-002 … (as of <red> it doesn't compile or load on head's code)`.

## Expected Behaviour

The replay uses the red commit's test file with the base's changes since then merged in (a
three-way merge of the red commit's file, the file where the red commit branched from the base,
and the base's file). When that equals head's file, nothing changed on the branch and the
scenario isn't replayed, so the gate passes. When the merge conflicts, the red commit's file is
replayed as before.

## Unchanged Behaviour

A test weakened by the branch after such a merge is still caught: the replayed file is the merged
one, so the weakening fails as `test-weakened`, not as `test-changed`. GATE-163 (a fixture changed
only by the base) keeps passing. When the base and the red commit edited the same lines, the merge conflicts and the
replay uses the red commit's file as before (GATE-181), so a merge never invents a resolution. A binary file both sides changed differently, a link and a submodule are never
merged: the replay treats them as before (GATE-183). A merged file is written into the replay in
working-tree form, with the repository's line-ending and filter settings applied (GATE-184).

## Impact

`crates/sj-core/src/gate/test_drift.rs`, `crates/sj-cli/tests/it/gate_test_drift.rs`,
`README.md`, `site/manual.html`, `CHANGELOG.md`.
