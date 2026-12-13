## Why

`sj verify` promises the gate's checks except red-on-base, and only `verify: ok` means done.
But the gate also runs the test audit (`audit::run`, AUDIT-013) and spec drift (`drift::run`,
DRIFT-010), and verify runs neither. So verify prints `verify: ok` while CI fails on a
removed, skipped, focused, weakened or assertion-free test, on an allow trailer without a
reason, or on drift under `[drift] fail = true`.

It happened on change `prove-red-against-base-source`. Three new tests asserted only inside
helper functions not listed in `[audit] assert_helpers`. `sj verify` passed, and the gate failed
with `fail    assertion-free-test <file> › <test>`. A fixture reproduces it with sj 0.6.2
(c976bf5): one test that asserts through a same-file helper `check()` gives `verify: ok`
locally and `gate: fail — 1 problem` on the same tree.

## What Changes

- `sj verify` runs the gate's audit test checks (never the registry lookups) over the same
  range as the gate: the merge-base with the default branch to the working tree, for the whole
  branch, not only the change's scenario tests. Each audit failure is a verify problem printed
  with the gate's line and its fix hint and `Specjutsu-Allow:` trailer. Warnings go with
  verify's other warnings. Findings allowed by a trailer with a reason are not problems.
- `sj verify` runs the gate's drift check the same way. Under `[drift] fail = true`, each
  failing finding is a problem with the gate's reason. Otherwise drift findings are warnings,
  as in the gate.
- The sj-verify skill's table lists the audit and drift lines and what to do about each.

Not in this change: teaching the audit to count assertions inside helpers in the same file
(it would change the gate as well), or scoping the audit to the change's tests (an `#[ignore]`
elsewhere would still fail only in CI).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: `sj verify` reports the gate's audit and drift findings.

## Impact

- `crates/sj-core/src/agent_loop/verify.rs`: calls `audit::run` (registry off) and
  `drift::run`, and maps their findings to problems and warnings.
- `crates/sj-cli/src/main.rs` (verify output): prints a problem's `Specjutsu-Allow:` trailer
  under its fix hint, as `sj gate` does.
- The sj-verify skill template and its generated copies.
- Verify takes a few seconds longer on large branches. The audit and drift only read git and
  files; they run no tests and make no network calls.
