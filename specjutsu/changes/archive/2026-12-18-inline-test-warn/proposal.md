## Why

The test-drift check (GATE-150..157) replays a scenario's tests as its last `test(<ID>)` commit
left them. A Rust test inside a source file (`#[cfg(test)]` in `src/lib.rs`) can't be replayed
without the code around it, so the check skips it. It skips it silently: the gate prints
`gate: pass` and nothing says that the scenario's test was never compared. Someone who weakens
an inline test after its red commit gets no signal, and the reader can't tell "checked and
fine" from "not checkable".

Size: small

## What Changes

- When the test-drift check would replay a scenario's test but it is a Rust test inside a
  source file, the gate prints `warn    test-unchecked <ID> <test> (inline in <file>, not
  replayed)` and still passes. A warning only: GATE-011 already fails such a test as
  unverifiable unless `--allow-unverifiable`, so the gate never passes silently.
- README and the manual's test-drift section name the warning.

## Capabilities

### Modified Capabilities

- `gate`

## Impact

`crates/sj-core/src/gate/test_drift.rs`, `README.md`, `site/manual.html`, `CHANGELOG.md`.
