# Delta: loop

## ADDED Requirements

### Requirement: A red run counts as red on base only before its source changed
`sj verify` and `sj task done` SHALL count a red ledger record from `sj test` as red on base
only when, at that record's tree, every source file that differs between the merge-base and
the working tree has its merge-base content. Files the branch does not change SHALL NOT be
compared. A red record the gate recorded on base SHALL count as it does today. A red record
whose tree is not in the repository SHALL NOT count. Without a merge-base, or when it is HEAD,
every red record SHALL count as today. An added or modified scenario with no counting red
record SHALL be reported `unproven <ID> (red only after source changed: <files>)`, listing the
changed source files that differed at its latest red record, or
`unproven <ID> (red run's tree is gone)`, followed by the same `fix:` line as other unproven
scenarios. In verify's unspecified-change check, an implemented scenario not marked `[keep]` with no counting red
record SHALL NOT count as covering a source change, and the `unspecified change` line SHALL be
followed by a `fix:` line starting `        fix: run sj gate --base <base> to check <IDs> on the
base code; if they pass there, ` and going on with the gate's hint (LOOP-090), naming the
implemented scenarios it did not count.

#### Scenario: LOOP-080 A red run after the source changed does not prove an added scenario
- **WHEN** a branch off `main` adds AUTH-006 and AUTH-007, runs the AUTH-007 test red while `src/auth.rs` still matches `main`, merges a later `main` that changed `src/billing.rs`, edits `src/auth.rs`, runs the AUTH-006 test red, edits `src/auth.rs` again and runs both tests green, with no gate run
- **THEN** `sj verify` prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, prints no unproven line for AUTH-007, and exits 1
- **AND** once `sj gate --base main` has proven AUTH-006 `red:assert`, `sj verify` prints `verify: ok`

#### Scenario: LOOP-082 A weak test for an existing scenario does not cover a source change
- **WHEN** `main` has scenario WEB-001 with no test and `hidden()` in `src/lib.rs` returning `(403, None)`, and a branch changes it to `(404, Some("/login"))`, adds a test for WEB-001 asserting only that the redirect is `None`, runs it red, changes `hidden()` to `(404, None)` and runs it green
- **THEN** `sj verify` prints `unspecified change: src/lib.rs` followed by a line starting `        fix: run sj gate --base main to check WEB-001 on the base code; if they pass there, `, and exits 1

#### Scenario: LOOP-085 A red run whose tree is gone does not count
- **WHEN** the only red record for AUTH-006 names no tree the repository has (a missing object, an id that isn't a full id of the repository's object format, or another kind of object), and its latest record passed
- **THEN** `sj verify` prints `unproven AUTH-006 (red run's tree is gone)` followed by a line starting `        fix: run sj gate --base main`, and exits 1

#### Scenario: LOOP-086 Strict task done refuses a red run after the source changed
- **WHEN** mode is `strict` and task 2.1 names AUTH-006 on the branch of LOOP-080
- **THEN** `sj task done <change> 2.1` leaves `tasks.md` unchanged, prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, and exits 1

#### Scenario: LOOP-087 An implemented keep scenario still covers a source change
- **WHEN** `main` has scenario WEB-002 marked `[keep]` with no test, and a branch adds a test for WEB-002 that has only `passed` records in the ledger, edits `src/lib.rs`, and names no other scenario
- **THEN** `sj verify` prints no `unspecified change` line, as the gate never counts a `[keep]` scenario as linked

#### Scenario: LOOP-088 [keep] On the default branch a red run after a source edit still counts
- **WHEN** a change that adds AUTH-006 is worked on `main` itself, so the merge-base is HEAD, and `src/auth.rs` is edited before the AUTH-006 test runs red and then green
- **THEN** `sj verify` prints no unproven line for AUTH-006 and prints `verify: ok`
