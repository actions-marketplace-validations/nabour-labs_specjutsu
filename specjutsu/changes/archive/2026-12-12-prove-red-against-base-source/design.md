# Design: prove red against base source

## Context

The ledger's `proven` means "a red record, then a pass on a different tree"
(`ledger::report`). `sj verify` and `sj task done` use it as a stand-in for the gate's
red-on-base run, and verify's unspecified-change check uses it to decide whether an
implemented scenario might be `green:linked` (GATE-060). Neither asks what the source looked
like at the red run. Reproduced in a fixture: a weak test, red only against a buggy first edit,
gave `verify: ok` while `sj gate --base main` failed with `unspecified change: src/lib.rs`.

Every `sj test` record already stores `tree`, a real git tree written by `git write-tree` on a
temporary index, so the tree's files can be compared with the merge-base without running
anything.

## Goals / Non-Goals

Goals: `verify: ok` no longer hides an `unspecified change` or `green-on-base` the gate will
report for this reason; the check costs no test run; the fix is a command that exists.

Non-goals: running base inside `sj verify` or `sj test`; changing the gate, the ledger format
or `sj ledger`'s `proven` column; catching a test that is red on base for the wrong reason, or a test weakened after its red run
(only source files are compared, not the test).

## Decisions

- **Compare only the source files the branch changes.** The changed set is the classifier's
  source files that differ between the merge-base and the working tree. For each, the file in
  the red record's tree must equal the merge-base's. Rejected: comparing whole trees, which
  fails whenever the red run included a new test file or the branch merged a later `main`.
- **Block, with the gate as the fix.** A scenario left without a counting red record is an
  `unproven` problem, with the existing `fix: run sj gate --base <base>` line (LOOP-061), and
  the gate's red-on-base record (`base` set) counts as before (LOOP-060). Stub-first TDD, which
  edits source before the red run, now needs one local gate run. Rejected: a warning only,
  which keeps `verify: ok` from meaning the gate will pass, against the project's "only
  `verify: ok` means done" rule.
- **Run nothing on base inside verify.** Rejected for now: a temporary-worktree base run in
  `sj verify`. `sj gate --base` already does it on request; doing it every time costs a full
  base build and test run.
- **No `sj test` warning.** Rejected: warning on every red run after a source change. Strict
  `sj task done` already refuses at the point the test is declared finished (LOOP-086), which
  is early enough, and the warning would repeat on every stub-first run.
- **A missing tree counts as not run on base.** Trees written by `write-tree` are unreachable
  and `git gc` prunes them after its expiry. Rejected: trusting the record, which reopens the
  same hole. The fix line still applies.

## Risks / Trade-offs

- Every change with more than one task needs a local `sj gate --base <default branch>` run
  before `sj verify` passes: from the second task on, a scenario's red run comes after an
  earlier task's source edit, and the rule can't tell which changed files its test depends on
  without running base. A stub written before the test needs it too. One gate run proves every
  scenario of the branch, at about the cost of CI's base run; strict `sj task done` needs it
  before closing each such task. Chosen over a warning so that `verify: ok` still means the
  gate passes. The sj-apply and sj-verify skills say when to run it.
- A merge-base moved by rebasing onto a `main` that changed the same source file makes old red
  runs stop counting. The gate run fixes it.
- Without a merge-base (LOOP-067), or on `main` itself, nothing changes.
- `sj task done` now runs the gate's classification against the merge-base whenever the task
  names a scenario, not only when the ledger leaves one unproven.
- When that classification fails, `sj task done` notes it and does not check red runs against
  base source; `sj verify` fails on the same error, so `verify: ok` still covers it.
