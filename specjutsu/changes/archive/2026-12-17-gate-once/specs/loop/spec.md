## ADDED Requirements

### Requirement: A red run after the source changed waits for the gate mid-change
A change is mid-change for this rule when its `tasks.md` has at least one checked task naming
a scenario and at least one unchecked task. When a scenario would be reported
`unproven <ID> (red only after source changed: <files>)` and every checked change that targets
it is mid-change, `sj verify` SHALL instead print
`awaiting-gate <ID> (red only after source changed: <files>)` with the same `fix:` line, and
SHALL NOT count it as a problem. With such lines and no problems it SHALL end with
`verify: awaiting gate (<N> scenario)`, or `scenarios` when N is not 1, SHALL NOT print
`verify: ok`, and SHALL exit 0. No other unproven reason SHALL be deferred. `sj verify --json`
SHALL list the deferred scenarios under `awaiting_gate`, each with its `id`, `message` and
`hint`, and SHALL omit the key when there are none. `sj task done` SHALL judge the change as it
is before the box is checked, SHALL NOT refuse a task for a deferred scenario in `strict` mode,
and SHALL print the same `awaiting-gate` line for it. Wherever another requirement says
`sj verify` prints or keeps `verify: ok` when there are no problems, a scenario awaiting the
gate takes precedence: the last line is `verify: awaiting gate (…)` instead. Warnings, notices
and exit codes are as those requirements say.

#### Scenario: LOOP-137 Verify waits for the gate only between the first scenario task and the last
- **WHEN** AUTH-006's only red run came after `src/auth.rs` changed, AUTH-007 is proven, and the change's tasks are 1.1 `(no-scenario: docs)`, 1.2 naming AUTH-007 and 2.1 naming AUTH-006
- **THEN** with only 1.1 checked, `sj verify` prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` and exits 1
- **AND** with 1.1 and 1.2 checked, it prints `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, ends with `verify: awaiting gate (1 scenario)`, prints no `verify: ok`, and exits 0
- **AND** with all three checked, it prints the `unproven AUTH-006` line again and exits 1

#### Scenario: LOOP-138 One gate run turns awaiting into ok
- **WHEN** `sj verify` has ended `verify: awaiting gate (1 scenario)` for AUTH-006, and `sj gate --base main` then proves AUTH-006 `red:assert`
- **THEN** `sj verify --fresh` prints no `awaiting-gate` line, prints `verify: ok` and exits 0

#### Scenario: LOOP-139 Other unproven reasons are not deferred
- **WHEN** a mid-change change targets AUTH-006, red only after `src/auth.rs` changed, and AUTH-008, which has only `passed` records
- **THEN** `sj verify` prints `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)` and `unproven AUTH-008 (no red run recorded)`, prints no `verify: awaiting gate` line, and exits 1

#### Scenario: LOOP-140 Another change's progress does not defer a scenario
- **WHEN** change `auth` is mid-change with AUTH-006 red only after source changed, and change `billing` has no checked task and targets BILL-001, also red only after source changed
- **THEN** `sj verify` prints `awaiting-gate AUTH-006` and `unproven BILL-001 (red only after source changed:` lines, and exits 1

#### Scenario: LOOP-141 JSON lists what is awaiting the gate
- **WHEN** `sj verify --json` runs with AUTH-006 awaiting the gate and nothing else wrong
- **THEN** the object has `ok` true, no problem of kind `unproven`, and `awaiting_gate` holding one entry with `id` `AUTH-006`, a `message` containing `red only after source changed: src/auth.rs` and a `hint` starting `run sj gate --base main`

#### Scenario: LOOP-142 Strict task done closes a task that is awaiting the gate
- **WHEN** mode is `strict`, task 1.1 naming AUTH-007 is checked, and `sj task done auth 2.1` runs for the last open task, which names AUTH-006, red only after `src/auth.rs` changed
- **THEN** the box of 2.1 is checked, the output has `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)`, and it exits 0
- **AND** `sj verify` then prints `unproven AUTH-006 (red only after source changed: src/auth.rs)` and exits 1

#### Scenario: LOOP-143 Guided task done names the gate instead of warning
- **WHEN** mode is `guided`, task 1.1 naming AUTH-007 is checked, and `sj task done auth 2.1` runs for a task naming AUTH-006, red only after `src/auth.rs` changed
- **THEN** the box of 2.1 is checked, the output has `awaiting-gate AUTH-006 (red only after source changed: src/auth.rs)` followed by a line starting `        fix: run sj gate --base main`, has no line containing `unproven AUTH-006`, and it exits 0

## MODIFIED Requirements

### Requirement: Task completion can require proof
`sj task done <change> <task-number>` SHALL check that task's box in `tasks.md` and change no other byte. In `strict` mode it SHALL refuse, exiting 1 and naming each unproven ID, unless the ledger shows red-before-green and a latest green result for every scenario the task names. A scenario that is awaiting the gate (LOOP-142) is the exception and SHALL NOT cause a refusal. In `guided` and `advisory` modes it SHALL check the box and print a warning for each unproven ID.

#### Scenario: LOOP-004 Strict mode refuses an unproven task
- **WHEN** mode is `strict` and task 2.1 names AUTH-005, which has only `passed` records in the ledger
- **THEN** `sj task done add-oauth-login 2.1` leaves `tasks.md` unchanged and prints `unproven AUTH-005 (no red run recorded)`, exiting 1

#### Scenario: LOOP-005 Guided mode warns but completes
- **WHEN** mode is `guided` with the same ledger
- **THEN** the box is checked and a warning names AUTH-005

### Requirement: sj verify is the local check before a PR
`sj verify [<change>]` SHALL run the tests linked to the change's added and modified scenarios, and report failing tests, orphans, `sj spec check` problems, unproven scenarios (per the ledger), and the gate's unspecified-change and exemption rules against the merge-base with the default branch. It SHALL NOT run red-on-base. It SHALL print `verify: ok` and exit 0 when there are no problems and no scenario is awaiting the gate (LOOP-137), and one line per problem with exit 1 when there is any problem. With no problems and a scenario awaiting the gate it SHALL end as LOOP-137 says.

#### Scenario: LOOP-006 Verify catches what the gate would catch
- **WHEN** the change adds AUTH-005 with a passing test and AUTH-006 with no test
- **THEN** `sj verify` prints `untested AUTH-006` and exits 1

#### Scenario: LOOP-007 Verify passes a finished change
- **WHEN** every added scenario has a passing test proven red-before-green and `sj spec check` is clean
- **THEN** `sj verify` prints `verify: ok` and exits 0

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
scenarios. Between a change's tasks, the `red only after source changed` line is printed as `awaiting-gate` and is not a problem (LOOP-137).
In verify's unspecified-change check, an implemented scenario not marked `[keep]` with no counting red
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

#### Scenario: LOOP-088 On the default branch a red run after a source edit still counts
- **WHEN** a change that adds AUTH-006 is worked on `main` itself, so the merge-base is HEAD, and `src/auth.rs` is edited before the AUTH-006 test runs red and then green
- **THEN** `sj verify` prints no unproven line for AUTH-006 and prints `verify: ok`
