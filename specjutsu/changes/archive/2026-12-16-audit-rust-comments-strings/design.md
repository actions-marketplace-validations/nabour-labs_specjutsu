## Context

PR #149 made `scan_rust` match lines on a copy with string bodies blanked (`blank_rust_strings`, built on the shared lexer `rust_spans`). Two gaps were left; both are reproduced on main (ba320e0):

1. Block comments are still read as code by `scan_rust`. Line comments are already skipped, because a `//` line never starts with `#[` or `fn`.
2. `rust_functions` matches `fn` headers on the raw content, so a `fn` inside a string becomes a function. Counts for functions with the same name are summed, so an asserting `fn` in a string makes a real, non-asserting function with that name a helper.

## Goals / Non-Goals

**Goals:**
- Block comments never start a test or a skip (AUDIT-067, AUDIT-068).
- `fn` items in strings and comments are never same-file helpers (AUDIT-069).

**Non-Goals:**
- Python and JS. Their scanners already step over strings and comments.

## Decisions

1. **`scan_rust` also blanks block comments, but keeps line comments.** The blanking pass in `scan_rust` now also covers `RustSpan::Comment` spans that start with `/*`. Line comments stay because `// spec:` links tests and is read from them. Rejected: blanking every comment, which would break `// spec:` links.

2. **`rust_functions` finds names on a copy with strings and all comments blanked.** It still finds each function's end with `rust_item_end` on the original content. Offsets and line numbers match, because blanking keeps every byte position and line break. A commented-out `fn` already had a blank body (helper bodies are read with comments blanked), but leaving it out of the list is simpler and costs nothing. Rejected: filtering found functions afterwards by checking whether their header falls inside a span, which needs a second lookup for the same result.

3. **The audit's own `#[ignore]` check reads blanked lines when a block comment ends above a test.** `AuditTest::from` reads the lines above each test again to find `#[ignore`, separately from `scan_rust`. In a `.rs` file, if one of those lines contains `*/`, it reads them from `blank_rust_strings_and_block_comments` instead (AUDIT-068). Rejected: always blanking, which costs a lexer pass per test for a rare case.

## Risks / Trade-offs

- [A test whose header line also opens a block comment, e.g. `#[test] /* note */`] → the comment's bytes become spaces, so the line still matches.
- [Cost] → one lexer pass per Rust file instead of none, for `rust_functions`. The content is already in memory.
