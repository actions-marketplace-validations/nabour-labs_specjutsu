## Why

Subagents running a task's tests sometimes start a second `sj test` run while the first is still
going. A run over the shell's timeout (about two minutes) is moved to the background, and an agent
that sees "moved to the background" starts another copy. The runs share the CPU and the build
directory, so each takes longer, and the implementer in the `inline-test-warn` change spent about
15 minutes on a task that should take a few. The ledger is safe (each run appends in one write),
so nothing is corrupted, but time is wasted. The `sj-tests`, `sj-implement` and `sj-single`
prompts say nothing about it.

Size: small

## What Changes

- The test-writer, implementer and single prompts each gain a rule: run `sj test` one run at a
  time, and when a run is moved to the background, wait for it to finish instead of starting a
  second copy.

## Capabilities

### Modified Capabilities

- skills: the `sj-apply` prompts.

## Impact

- `skills/sj-apply/test-writer-prompt.md`, `implementer-prompt.md`, `single-prompt.md`, their
  copies under `crates/sj-adapters/assets/` (via `scripts/sync-adapter-assets.sh`), and CHANGELOG.md.
