## Why

Two nits from the review of `replay-abort-fix` (GATE-170) are left in `run_in_checkout`. The code
chooses between "unverifiable" and "stop the gate" by comparing the string `names.check` with
`"test-drift"`, so a rename of that label silently turns the stop into the old skip. And the
error it raises reads `AUTH-004: test target `it` ended on the test commit's tests before
reporting a result`, which borrows `names.place` (a phrase made for other messages) and repeats
what the `test-drift can't be checked for AUTH-004` wrapper already says.

Size: small
Exempt: refactor — a boolean field replaces the string compare and the message drops a redundant phrase; the facts it names (`test-drift`, the scenario and the test target) and the exit code do not change, and GATE-170, GATE-171 and GATE-172 already cover them.

## What Changes

- `CheckoutNames` gets a `stop_on_unfinished` field, set by the test-drift replay, in place of the `names.check == "test-drift"` compare.
- The error reads `<ID>: test target `<name>` ended before reporting a result`.

## Capabilities

### Modified Capabilities

None: behaviour is unchanged.

## Impact

- `crates/sj-core/src/gate.rs` and `crates/sj-core/src/gate/test_drift.rs` only.
