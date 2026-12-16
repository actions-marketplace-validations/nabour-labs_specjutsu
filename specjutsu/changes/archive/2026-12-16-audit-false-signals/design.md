## Context

Three false results in the test audit, all reproduced on main (92333ee) with `sj audit --base main`:

1. `AuditTest::from` marks a test skipped when its raw text contains `pytest.skip(`. It does
   not use the comment-blanked text that counting has used since AUDIT-046
   (`testscan::blank_comments`).
2. `scan_rust` reads `content.lines()` one at a time with no lexer state. So a line inside a
   string that starts with `#[test]` sets `pending_test`, and the next `fn` line inside
   the string becomes a test with no assertions.
3. `check_helpers` compares helpers by `(file, name)`. A helper whose file changed has no
   base counterpart, so a partial loss is never reported. The archived
   `audit-follows-same-file-helpers` design called this out as a risk.

## Goals / Non-Goals

**Goals:**
- Comments never add a skip marker (AUDIT-060), and live calls still do (AUDIT-061).
- Text inside Rust strings never makes a test (AUDIT-062, AUDIT-063).
- A helper that moves to another file and loses some assertions is reported once
  (AUDIT-064, AUDIT-065, AUDIT-066).

**Non-Goals:**
- `pytest.skip(` inside a string literal. Comments are the reported case. Strings would need
  a Python string blanker, and putting this text in a string is rare.
- `def test_…` or `it(` inside strings in Python and JS. The Python scanner already skips
  triple-quoted lines (AUDIT-019), and the JS tokenizer already steps over strings.
- Rust `fn` items inside strings that are read as same-file helpers (`rust_functions`). This
  is a separate, smaller false signal; the report lists it as a follow-up.

## Decisions

1. **The `pytest.skip(` check reads the comment-blanked text.** This is the same text as
   `blank_comments(file, text)`, which counting already uses. Rejected: a regex for
   `^\s*#` lines, which misses a trailing comment after code.

2. **`scan_rust` reads a copy of the file with string contents blanked.** A new
   `blank_rust_strings(content)` uses the lexer that `blank_rust_comments` already has
   (`skip_string`, `skip_raw_string`, `skip_char_or_lifetime`, `skip_block_comment`). It
   replaces each byte inside a string literal with a space and keeps line breaks, the
   quotes and comments. Line numbers and byte offsets stay the same. `scan_rust` matches
   attributes and `fn` headers on the blanked lines, and finds body ends on the original
   content as before. An `#[ignore = "reason"]` still matches because its quotes stay.
   Rejected: tracking an "inside a string" flag line by line in `scan_rust`, which would
   repeat the lexer.

3. **Moved helpers are matched by name (chosen with the user).** In `check_helpers`, a head
   helper `(Y, n)` with no base entry `(Y, n)` is compared with the base entries `(X, n)`,
   where `X ≠ Y` and head has no `(X, n)`. If several match, the one with the most
   assertions is used, the same rule as `moved_from` for tests. Rejected: following git
   renames (`git diff -M`). It is exact for whole-file renames but misses a helper moved
   into an existing file, a file split, and a rename that git does not detect after heavy
   edits.

4. **A loss to zero stays on the callers.** A helper with no assertions at head is not a
   helper there, so it has no head entry, and AUDIT-036 still reports exactly one finding,
   on the moved test. Because only helpers that still assert are compared by name, one
   edit never gives two findings.

## Risks / Trade-offs

- [Two unrelated helpers with the same name: one deleted from `a.rs`, one new in `b.rs` with
  fewer assertions] → reported as weakened. It can only over-report, and a
  `Specjutsu-Allow:` trailer clears it.
- [A helper copied (not moved) to a new file with fewer assertions] → not compared, because
  the original still exists at head (AUDIT-066). Accepted: the original's callers still use
  the full helper.
- [Blanking strings costs one more lexer pass per Rust test file] → it is linear and runs on
  content already in memory.
