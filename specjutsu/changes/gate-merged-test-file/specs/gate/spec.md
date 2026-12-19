## ADDED Requirements

### Requirement: The test-drift replay keeps the base's changes to the test files
When a file the test-drift check would restore from a scenario's last `test(<ID>)` commit was
also changed on the base branch since that commit branched from it, and the base was merged in,
the gate SHALL replay that commit's file with the base's changes merged in (a three-way merge). If
the merged file equals head's, the file SHALL NOT count as changed since the test commit. If the
merge conflicts, the gate SHALL replay the commit's file unchanged.

#### Scenario: GATE-179 A base merge that edits the red commit's test file is not a change
- **WHEN** `test(TXT-002): red` adds TXT-002's test to `tests/slug.rs`, which also holds a test calling `demo::old_name()`, `feat(TXT-002): green` follows, and then main renames `old_name` to `new_name` in `src/extra.rs` and `tests/slug.rs` and is merged into the branch
- **THEN** `sj gate --base main` passes with no `test-changed` or `test-weakened` line

#### Scenario: GATE-180 A weakening after such a merge is still caught
- **WHEN** after the merge of GATE-179, a `chore: tidy` commit on the branch weakens TXT-002's test in `tests/slug.rs` so that lazy code passes it
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened TXT-002`, and no `test-changed` line
