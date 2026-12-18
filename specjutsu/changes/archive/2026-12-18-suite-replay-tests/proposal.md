## Why

The test-drift replay (GATE-150..172) has CLI tests for Cargo targets, a pytest runner that
writes no report (GATE-161) and a shell runner under the `junit` runner (GATE-166..168). The
`vitest` path through `pnpm` is not tested at all: not that the replay installs the suite's
dependencies first, not that a vitest test weakened after red is caught, and not what happens
when the runner dies before it reports the test. The gate's behaviour there is unchecked, so a
change to the suite replay could break it unseen.

Exempt: chore — adds tests only; the gate's behaviour does not change.

## What Changes

- Add CLI tests, with a fake `pnpm` on PATH, that pin the vitest drift replay: it installs first,
  a weakened test fails the gate, and a runner that dies before reporting the test is weakened.

## Capabilities

### Modified Capabilities

- gate: scenarios GATE-173..175, all `[keep]`.

## Impact

- `crates/sj-cli/tests/it/` only: one new test module. No source changes.
