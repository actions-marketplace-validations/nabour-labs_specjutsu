## Why

Two branches that each add a scenario pick the next free ID from their own checkout, so
they can both pick the same one. `sj spec validate` catches a duplicate only when both
copies are in one tree, and neither `sj gate` nor `sj verify` checks IDs at all. Both PRs
pass, and once both merge, two different scenarios share an ID and the trace mixes up their
tests. It happened in a user's project (`CRMAUTH-021`) and twice in this repository
(CONF-064..066 renumbered to CONF-071..073, and the AUDIT renumbering in
audit-ignores-commented-assertions), each found and fixed by hand.

## What Changes

- `sj gate` and `sj verify` fail with `id-taken <ID>` when the branch adds a scenario ID
  that the base branch's tip also has (in `specs/` or an open change), with a different
  scenario. The fix line names the next ID free on both sides.
- They fail with `duplicate-id <ID>` when the head tree itself has the same ID twice, as
  after merging the base branch into a clashing branch.
- The same scenario on both sides (same name and steps, e.g. a stacked branch whose parent
  merged first) is not a clash.

## Capabilities

### New Capabilities

### Modified Capabilities

- gate: a new requirement, scenario IDs added by a branch are free on the base branch.
- loop: `sj verify` reports the same problems.

## Impact

- `crates/sj-core/src/gate.rs`: `prepare` reads the base tip's spec files as well as the
  merge-base's and computes the clashes; `evaluate` turns them into failures with a fix.
- `crates/sj-core/src/agent_loop/verify.rs`: reports them as problems.
- Docs: the gate and verify pages, and the CHANGELOG.
