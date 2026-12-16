## Why

The audit counts assertions with a regex over a test's text, comments included. So commenting
an assertion out, the easiest way to make a failing test pass, is not reported. On main
(3ef611a), a change that comments out the only assertion of six tests (Rust, TypeScript and
Python; line, trailing and block comments) gets `audit: clean`, and still does after
`language-neutral-test-discovery` (430f2d2), which leaves out comment lines only in other
languages. `sj gate` and `sj verify` run
the same audit, so `verify: ok` hides it too.

Calls to same-file helpers are already skipped on comment lines (AUDIT-033), but not in a
comment after code.

## What Changes

- Text in comments no longer counts as an assertion, a configured `assert_helpers` call or a
  same-file helper call: Rust and JS/TS `//` and `/* */`, Python `#`, whether the comment
  stands on its own line or follows code.
- A comment marker inside a string (`"http://x"`, `"#1"`) doesn't start a comment.
- A commented-out `#[should_panic]` no longer counts.
- Editing a commented-out assertion is no longer a `rewritten-expectation` warning.

Not in this change: assertions inside string literals, including a Python body turned into a
triple-quoted string, and languages other than Rust, JS/TS and Python,
which already leave out comment lines.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `audit`: comments are left out when assertions are counted.

## Impact

- `crates/sj-core/src/testscan/`: a function that blanks comments, by language.
- `crates/sj-core/src/audit.rs`: counting, helper calls, `#[should_panic]` and
  `rewritten-expectation` read the blanked text.
- A new test whose only assertions are commented out now fails the gate and verify.
