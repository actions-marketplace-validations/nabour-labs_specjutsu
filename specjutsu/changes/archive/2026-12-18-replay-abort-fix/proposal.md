## Why

The test-drift check replays a scenario's tests as its last `test(<ID>)` commit left them,
against head's code. When the replayed tests live in a module of a test target
(`tests/it/a.rs`, declared by `mod a;` in `tests/it/main.rs`) and head's code aborts that test
binary before it reports, the replay reads as "ended early", which the gate treats as
unverifiable and the drift check then skips. The gate prints `gate: pass` for a test that was
weakened exactly so that head's code would not have to survive it. Found by reproducing the
case; a plain test target with the same abort, and a module test that panics, are both caught.

Kind: bug

## Current Behaviour

A branch has `test(AUTH-004): red`, then `feat(AUTH-004): green`, then a `chore` commit that
makes `add(2, 2)` abort and rewrites the test in `tests/it/a.rs` to use `add(1, 1)`.
`sj gate --base main` prints `gate: pass — 1 scenario proven (1 red:assert)` and exits 0.

## Expected Behaviour

The same branch exits 2 with a message naming `test-drift`, `AUTH-004` and the test target
`it`, as a replay that cannot run does (GATE-161). It is not reported as `test-weakened`,
because an aborted module binary does not say which of its tests did it.

## Unchanged Behaviour

A module test that panics on head's code still fails as `test-weakened`, and a plain test
target whose replay aborts still fails as `test-weakened`.

## Impact

`crates/sj-core/src/gate.rs` and `crates/sj-core/src/gate/test_drift.rs`; the manual and README
test-drift paragraphs name the new exit; CHANGELOG.
