## Why

`sj audit`, and the gate's `assertion-free-test` and `weakened-test` checks, count assertions
only in a test's own body, plus names listed in `[audit] assert_helpers`. A test that asserts by
calling a helper defined in the same file, such as `fn check(got: u32, want: u32) { assert_eq!(got, want) }`,
counts zero and fails the gate as `assertion-free-test`. This happened to three tests on
`prove-red-against-base-source`, and this repository's own history has several more commits
that inlined assertions only to satisfy the audit (58fd047, 06dfc38, 33b5adc,
`count-assert-cmd`). `assert_helpers` is per project, takes one name per helper, and nothing
points to it: the fix line says only "assert the behaviour the test exercises".

Extracting an assertion into a helper is ordinary test hygiene, and the audit punishes it. The
audit is there to catch tests an agent emptied or weakened, not tests that factor their checks.

## What Changes

- The audit counts a call to a same-file helper as one assertion. A helper is a function
  defined in the test's own file that is not itself a test and whose body asserts, directly or
  by calling another such helper (followed transitively, cycle-safe). Rust, Python and JS/TS.
- Each call counts one, so a test that drops a call to a helper is reported as `weakened-test`.
- A helper whose own assertion count drops is reported once, as
  `weakened-test <file> › <helper> (<before> → <after> assertions)`, not once per calling test.
- A call counts on a side only where that side's file still defines the helper, so callers of
  a helper whose definition was removed (for example replaced by an import) are reported as
  `weakened-test`.
- A test that is moved or renamed is compared with the base test it matches, so a helper
  emptied in the same change is still reported.
- The `assertion-free-test` fix line names `[audit] assert_helpers` for helpers defined in
  another file, which the audit does not follow.
- README and CHANGELOG document helper following.

Not in this change: following helpers across files (`tests/common/mod.rs`, imported modules);
`sj adopt` suggesting `assert_helpers`. `sj verify` running the audit is the separate change
`verify-runs-audit-and-drift`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audit`: assertion counting follows same-file helpers; helpers that lose assertions are
  reported; the `assertion-free-test` fix line names `assert_helpers`.

## Impact

- `crates/sj-core/src/audit.rs`: `count_assertions`, `AuditTest::from`, `scan_side`,
  `check_tests`, `hint`.
- `crates/sj-core/src/testscan/`: finding non-test function definitions and their extents
  (Rust `fn`, Python `def`, JS/TS `function` and `const name = (…) =>`), reusing
  `rust_body_end`, Python `block_end` and the JS tokenizer.
- `sj gate` changes with it, since it runs the same audit: tests it flagged before may now pass,
  and an edit that weakens a helper now fails it.
- No config or CLI changes.
