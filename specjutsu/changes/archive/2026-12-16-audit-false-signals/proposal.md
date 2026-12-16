## Why

Users reported weak tests that slipped past the audit locally. PRs #136, #137 and #145 closed
most of the gaps. Their reviewers found three more false results, and all three are on main
(92333ee). Because `sj gate` and `sj verify` run the same audit, these results show up there
too.

Kind: bug

## Current Behaviour

- A Python test whose body holds `# pytest.skip("flaky")` on its own line, or
  `x = 1  # pytest.skip("later")` after code, is reported as `skipped-test`. The skip check
  looks for `pytest.skip(` anywhere in the test's text, comments included.
- A Rust file with a string, or raw string, whose lines include `#[test]` and then
  `fn x() {}` gets `assertion-free-test tests/gen.rs › x`. The Rust scanner reads each line
  without knowing it is inside a string literal.
- A change that runs `git mv tests/a.rs tests/b.rs` and removes one of the two assertions of the
  helper `check` gets `audit: clean`. Helpers are compared only within one file, so the
  design for PR #137 (`audit-follows-same-file-helpers`, Risks) left this as a known gap.

## Expected Behaviour

- A `pytest.skip(` in a comment does not mark a test skipped. A live `pytest.skip(` call still
  does.
- Lines inside Rust string literals (normal, raw and byte strings) never start a test, an
  `#[ignore]` or a test function.
- A helper that moves to another file is matched to its base version by name. A drop in its
  count is reported once, as `weakened-test <head file> › <helper> (<before> → <after> assertions)`.

## Unchanged Behaviour

- A live `pytest.skip("flaky")` call added to a test is still `skipped-test`.
- A Rust test right after a multi-line raw string is still found.
- A new helper in a new file is not compared with a helper of the same name that stays in its
  own file.

## Impact

- `crates/sj-core/src/audit.rs`: the skip check reads the test's text with comments blanked,
  and `check_helpers` matches moved helpers by name.
- `crates/sj-core/src/testscan/mod.rs`: `scan_rust` reads lines with string contents blanked.
- Docs: CHANGELOG and the audit section of the manual.
