## Why

LOOP-100 says `sj verify` fails a test that asserts only through a helper in its own file. The
change `audit-follows-same-file-helpers` (AUDIT-030) makes the audit count such a helper, so
the two contradict each other. They were written in parallel and first met when this branch
merged `main`. What LOOP-100 is there to prove, that `sj verify` reports the audit's
`assertion-free-test`, still holds for a helper in another file, which the audit does not follow.

## What Changes

- LOOP-100's helper moves to `tests/common/mod.rs`, and its fix line is the new one that names
  `[audit] assert_helpers`.

LOOP-103 reuses LOOP-100's change; its own steps don't change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: LOOP-100.

## Impact

- `crates/sj-cli/tests/verify_audit.rs`. No source changes.
