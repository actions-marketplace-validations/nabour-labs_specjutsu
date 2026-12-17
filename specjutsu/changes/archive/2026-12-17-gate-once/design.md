## Context

`why_unproven_against_base` is shared by `sj verify` (verify.rs) and `sj task done` (task.rs).
It returns a reason string; `red only after source changed: <files>` is one of several.
The gate records its red-on-base proof in the ledger, so after one passing gate run both
commands already accept the scenario (LOOP-060, LOOP-080). No change to proof is needed, only
to when the missing proof is a problem.

## Goals / Non-Goals

**Goals:** no gate run between tasks; no way for a change to look finished without one.

**Non-Goals:** changing what counts as proof; changing `sj gate` or CI; detecting a test
written after its own task's code in tasks two and later (the gate does that, at the end).

## Decisions

1. **Decide from tasks.md.** A scenario's reason is deferred when an open change that targets
   it has at least one checked task naming a scenario and at least one unchecked task, judged
   before `sj task done` checks its box. Every checked change that targets the ID must qualify.
   Rejected: a `--mid` flag, which an agent could pass at any time, including before a PR.
2. **A checked no-scenario task doesn't count.** A docs task done first must not switch the
   first real task's code-before-test check off. Rejected: counting any checked task.
3. **Only the one reason.** `no red run recorded`, `red only on the passing tree` and
   `red run's tree is gone` stay problems; none of them is explained by an earlier task's code.
   Make the reason a variant the callers match on, not a prefix test on the message.
4. **A different summary line, exit 0.** Skills and people read `verify: ok` as done, so a
   deferred run must not print it. Rejected: `verify: ok (2 awaiting gate)`, which still
   matches a search for `verify: ok`; and exit 1, which is the failure we are removing.
5. **A different line prefix.** `awaiting-gate <ID>` rather than a downgraded `unproven <ID>`:
   the reviewer prompts treat any `unproven` line as a finding.
6. **No reopening tasks.** If the final gate says `green-on-base`, the test goes back to
   `sj-tests` with the task left checked, and the gate runs again. `sj` has no uncheck command
   and doesn't need one for this.

## Risks / Trade-offs

- A test that passes on base is found at the end of the change, after later tasks built on it,
  instead of after its own task. Accepted: the per-task reviewer still reads each test against
  the base code, and CI runs the gate regardless.
- `sj verify` exits 0 with scenarios awaiting the gate, so a script that only reads the exit
  code would pass mid-change. It can't pass a finished change: with all tasks checked the
  lines are problems again, and `sj spec archive` refuses open tasks.
