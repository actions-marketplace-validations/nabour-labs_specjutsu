## Why

The reviewer of PR #149 (`audit-false-signals`) found two more false results from the Rust side of the test audit. Both are still on main (ba320e0). `sj gate` and `sj verify` run the same audit, so they inherit these results.

Kind: bug

## Current Behaviour

- `scan_rust` reads text inside a `/* … */` block comment as code. A commented-out block holding `#[test]` and `fn old() {}` gets `assertion-free-test tests/cart.rs › old`. A block comment that ends on a line starting with `#[ignore]` (`#[ignore] */`) marks the test below it skipped.
- `rust_functions` lists `fn` items written inside string literals. In `tests/gen.rs`, a string holds `fn check(x: u32) { assert!(x > 0); }`, the file defines a real `fn check(x: u32) -> u32 { x }`, and `#[test] fn uses() { check(1); }` asserts nothing. The audit prints `audit: clean`, because the string's `check` makes the name a same-file helper.

## Expected Behaviour

- Text inside Rust block comments never starts a test or marks one skipped.
- A `fn` inside a Rust string literal or comment is not a same-file helper. In the case above, `uses` is reported as `assertion-free-test`.

## Unchanged Behaviour

- A test below a one-line block comment is still found (AUDIT-070).
- `// spec:` comments still link the test below them; existing scenarios cover this.

## Impact

- `crates/sj-core/src/testscan/mod.rs`: `scan_rust` also blanks block comments; `rust_functions` finds names on a copy with strings and comments blanked.
- Docs: README audit section, CHANGELOG.
