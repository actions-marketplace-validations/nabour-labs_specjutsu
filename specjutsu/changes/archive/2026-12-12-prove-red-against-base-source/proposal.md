# Proposal: prove red against base source

## Why

A user's `sj verify` printed `verify: ok`, and the CI gate then failed with
`unspecified change`. Their test for an existing scenario was weak: it checked only "no
redirect", and the old 403 had no redirect either. It went red locally only because the
code had already been changed (a buggy first attempt), so the ledger counted it red before
green. The gate runs the test on base, where it passes, so it recorded the scenario
`green:linked` (GATE-060) and reported the source change as unspecified. The same gap means
an added scenario whose test passes on base is only caught in CI (`green-on-base`), not when
the test is written.

The ledger calls a scenario proven when a red record comes before a passed record on a
different tree. It never asks whether the source at the red run still matched base, so a red
run after the code changed is taken as if it were a base run. The project promises "only
`verify: ok` means done", so verify must not pass what the gate will fail for this reason.

## What Changes

- `sj verify` and `sj task done` count an `sj test` red record as red on base only when, at
  that record's tree, every source file the branch changes still has its merge-base content.
  The gate's own red-on-base records still count as they do (LOOP-060).
- A scenario whose only red runs came after its source changed is reported
  `unproven <ID> (red only after source changed: <files>)`, with the existing
  `fix: run sj gate --base <base> …` line. **BREAKING** for branches that relied on such a
  red run: they now need one local `sj gate --base <base>` run, or a red run before the edit.
- An implemented scenario whose only red runs came after its source changed no longer covers
  a source change in verify's unspecified-change check, and that problem gets a `fix:` line
  pointing at `sj gate --base <base>`.
- A red record whose tree is no longer in the repository counts as not run on base.

## Capabilities

- Modified: `loop` (sj verify, sj task done)

## Impact

- `crates/sj-core/src/agent_loop/{mod.rs,verify.rs,task.rs}`: the unproven rule and the
  implemented-scenario filter in verify's unspecified-change check.
- `crates/sj-core/src/git.rs`: comparing a recorded tree's files with the merge-base.
- No change to the ledger format, the gate, or `sj test`.
- Docs and the sj-verify skill text that explain unproven lines.
