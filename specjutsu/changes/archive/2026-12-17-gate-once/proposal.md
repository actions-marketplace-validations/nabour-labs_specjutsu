## Why

From a change's second task on, a scenario's red run usually happens after an earlier task
already changed source files. `sj verify` and `sj task done` report that as
`unproven <ID> (red only after source changed: <files>)`, a problem, although nothing is wrong
yet: only the gate, which runs the test on the base code, can settle it. So `sj verify` fails
mid-change, a strict `sj task done` refuses the task, and `sj-apply` tells the controller to
run `sj gate --base` after every task. This happened four times in the last two changes.

The gate needs to run once, when every task is done.

## What Changes

- While a change has a done task that names a scenario and every problem with a scenario's
  proof is `red only after source changed`, `sj verify` prints
  `awaiting-gate <ID> (red only after source changed: <files>)` instead of an `unproven`
  problem. With nothing else wrong it ends `verify: awaiting gate (<N> scenario(s))` and exits
  0. It never prints `verify: ok` in that state.
- Once all the change's tasks are checked, the same scenario is an `unproven` problem again,
  with its `fix:` line, until the gate proves it.
- A strict `sj task done` checks the box for a task whose only unproven scenarios are awaiting
  the gate, and prints the same line.
- `sj verify --json` lists them under `awaiting_gate`.
- `sj-apply` runs `sj gate --base <default branch>` once, after the last task and before the
  final review, and again only if a later fix changes a test or a scenario.
- `sj-verify` and the two reviewer prompts treat an `awaiting-gate` line as expected, not as
  a finding.

Unchanged: `sj gate`, CI, every other `unproven` reason, and a change's first task.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: `sj verify` and `sj task done` defer one unproven reason mid-change.
- `skills`: when `sj-apply` runs the gate, and how the skills read an `awaiting-gate` line.

## Impact

- `crates/sj-core/src/agent_loop/{mod,verify,task}.rs`, `crates/sj-cli/src/main.rs`.
- Skills and prompts: `sj-apply`, `sj-verify`, `task-reviewer-prompt.md`,
  `re-review-prompt.md`, in the assets and their installed copies.
- README sections on `sj verify`, `sj task done` and the loop; CHANGELOG.
- No new dependencies, flags or config keys. `--json` gains one optional key.
