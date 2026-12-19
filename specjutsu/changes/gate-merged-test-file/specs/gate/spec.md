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

#### Scenario: GATE-181 [keep] A conflicting base change replays the commit's file
- **WHEN** `test(TXT-002): red` adds TXT-002's test to `tests/slug.rs` and also edits the line of the other test that calls `demo::old_name()`, `feat(TXT-002): green` follows, and then main renames `old_name` to `new_name` on that same line and in `src/extra.rs`, and is merged into the branch with the conflict resolved to `new_name`
- **THEN** the replay uses the red commit's `tests/slug.rs` as it is, so `sj gate --base main` exits 1 with `fail    test-changed TXT-002`

#### Scenario: GATE-182 [keep] A merged support file keeps its bytes
- **WHEN** TXT-002's test reads the first bytes of `tests/fixtures/name.txt`, a Latin-1 file holding `caf\xe9`, `test(TXT-002): red` edits its first line and main edits its last line and is merged into the branch
- **THEN** the replayed fixture holds the same bytes as head's, so `sj gate --base main` passes with no `test-weakened` line

#### Scenario: GATE-183 [keep] A binary fixture both sides changed is not merged
- **WHEN** `tests/fixtures/logo.bin`, a file holding NUL bytes, exists before the branch, `test(TXT-002): red` changes its bytes, `feat(TXT-002): green` follows, and main changes its bytes differently and is merged into the branch, the conflict resolved to main's bytes
- **THEN** `sj gate --base main` passes, with no `git merge-file` error

#### Scenario: GATE-184 [keep] A merged file is replayed in working-tree form
- **WHEN** `.gitattributes` sets `*.txt eol=crlf`, TXT-002's test compares the first line of `tests/fixtures/input.txt` with that of `tests/fixtures/expected.txt`, carriage return included, `test(TXT-002): red` edits `input.txt`, main edits another line of it and is merged into the branch, and a later branch commit edits a third line
- **THEN** the replayed `input.txt` has CRLF line endings like the rest of the checkout, so `sj gate --base main` passes with no `test-weakened` line

#### Scenario: GATE-185 [keep] A merged file in a subfolder project takes that folder's attributes
- **WHEN** the project of GATE-184 sits in `pkg/` of its repository and `eol=crlf` is set in `pkg/.gitattributes`
- **THEN** the replayed `pkg/tests/fixtures/input.txt` has CRLF line endings, so `sj gate --base main` passes with no `test-weakened` line
