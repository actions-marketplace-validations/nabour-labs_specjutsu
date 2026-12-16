## ADDED Requirements

### Requirement: sj verify reuses a passing run of an unchanged tree
Before it runs a scenario's tests, `sj verify` SHALL look up the scenario's latest ledger run: the
run of the scenario's most recent record. It SHALL reuse that run, and not run the tests again,
when all of these hold: the run's tree hash equals the work tree's hash now, or the two trees
differ only in Markdown files under the spec root; every test now linked to the scenario has a
record in that run; and every record of the scenario in that run passed, so a failed, skipped or
build-failed one blocks reuse. A reused scenario
SHALL count as passing, and `sj verify` SHALL record no new run for it. `sj verify` SHALL print
one line `info    cached <IDs> (same tree as their last passing run; --fresh re-runs them)`
before the `verify:` line, with the reused IDs comma-separated in the order verify checked them,
and `sj verify --json` SHALL list them under `cached`. With `--fresh`, `sj verify` SHALL run
every scenario's tests and reuse none.

#### Scenario: LOOP-122 Verify reuses a passing run on the same tree
- **WHEN** change `autorun-window` adds AUTO-007, proven red-before-green, and its last `sj verify autorun-window` run passed with no file changed since
- **THEN** a second `sj verify autorun-window` prints `info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)` and `verify: ok`, exits 0, and the ledger has no new record

#### Scenario: LOOP-123 A changed file runs the scenario again
- **WHEN** AUTO-007's last run passed and a file in the work tree changed after it
- **THEN** `sj verify autorun-window` runs AUTO-007's test, appends a record for it with the new tree hash, and prints no `cached` line

#### Scenario: LOOP-124 A failing run is never reused
- **WHEN** AUTO-007's latest run, on the current work tree, failed
- **THEN** `sj verify autorun-window` runs AUTO-007's test again and appends a record for it

#### Scenario: LOOP-125 A run that missed a linked test is not reused
- **WHEN** AUTO-007 is linked to two tests, and its latest record comes from a run of AUTO-008 on the current work tree that ran only the one test the two scenarios share
- **THEN** `sj verify autorun-window` runs AUTO-007's tests and prints no `cached` line

#### Scenario: LOOP-130 Spec and task edits keep a cached run
- **WHEN** AUTO-007's last run passed, and since then only `openspec/changes/autorun-window/tasks.md` changed (a task's checkbox was ticked)
- **THEN** `sj verify autorun-window` prints `info    cached AUTO-007 (same tree as their last passing run; --fresh re-runs them)` and the ledger has no new record

#### Scenario: LOOP-126 --fresh runs every scenario
- **WHEN** AUTO-007's last run passed on the current work tree
- **THEN** `sj verify autorun-window --fresh` runs AUTO-007's test, appends a record for it, and prints no `cached` line, and `sj verify autorun-window --json` lists `"cached": ["AUTO-007"]` before that

### Requirement: sj verify says how to fix each problem line of the common kinds
`sj verify` SHALL print a `fix:` line under every problem line of kind `untested`, `failing`,
`build-failed`, `orphan`, `uncovered`, `unknown`, `clarify` and `archive`, in addition to the
kinds that print one today. The fixes SHALL be:

- `untested <ID>`: `write a test that names <ID> (in its name or a spec: <ID> comment), then run sj test <ID>`
- `failing <test>  <ID>`: `run sj test <ID> to see the failure; fix the code, not the test (sj-debug if it is unexpected)`
- `build-failed <ID>` and `build-failed <file>`: `run sj test <ID> to see the compile error` and `fix the compile error in <file>`
- `orphan <ID> <test>`: `correct the ID in the test, or add scenario <ID> to a spec`
- `uncovered <ID>`: `name <ID> in a task of the change's tasks.md`
- `unknown <ID> (…)`: `a task names <ID>, which no scenario defines: correct the ID or add the scenario`
- `clarify <question> (…)`: `answer it with the user (sj-clarify), then replace the marker`
- `archive <change>: …`: `correct the delta spec so sj spec archive can merge it (sj spec validate <change> shows the same)`

`sj verify --json` SHALL carry each as the problem's `hint`.

#### Scenario: LOOP-127 An untested scenario says how to test it
- **WHEN** change `autorun-window` adds AUTO-007 and no test names it
- **THEN** `sj verify autorun-window` prints `untested AUTO-007` followed by `        fix: write a test that names AUTO-007 (in its name or a spec: AUTO-007 comment), then run sj test AUTO-007`

#### Scenario: LOOP-128 A failing test and an orphan say how to fix them
- **WHEN** AUTO-007's test fails, and a test `auto_099_ghost` names AUTO-099, which no spec defines
- **THEN** `failing … AUTO-007` is followed by `        fix: run sj test AUTO-007 to see the failure; fix the code, not the test (sj-debug if it is unexpected)`, and `orphan AUTO-099 …` is followed by `        fix: correct the ID in the test, or add scenario AUTO-099 to a spec`

#### Scenario: LOOP-129 Spec-check problems say how to fix them
- **WHEN** change `autorun-window` adds AUTO-008 that no task names, and its proposal.md has `[NEEDS CLARIFICATION: which window?]`
- **THEN** `uncovered AUTO-008` is followed by `        fix: name AUTO-008 in a task of the change's tasks.md`, and the `clarify which window? (…)` line is followed by `        fix: answer it with the user (sj-clarify), then replace the marker`
