## Context

`count_assertions` runs one regex per language over a test's raw text. `call_text` removes
comment lines, but only for same-file helper calls and only where the comment starts the line.
`#[should_panic]` is looked for in every line above the test, comments included.

## Goals / Non-Goals

**Goals:**

- An assertion that does not run because it is commented out never counts, in Rust, JS/TS and
  Python, for direct assertions, configured helpers and same-file helpers alike.
- No live assertion stops counting because a string holds `//`, `/*` or `#`.

**Non-Goals:**

- Assertions inside string literals, including Python code wrapped in a triple-quoted string.
  They count today and still will.
- Assertions made unreachable in other ways (`if false`, code after `return`, `#[cfg(any())]`).
- Other languages: they keep the comment-line rule `language-neutral-test-discovery` added.

## Decisions

1. **Blank comments once, then run the existing regexes.** A new function in `testscan`
   returns the text with each comment character replaced by a space and line breaks kept, so
   line-based rules still work. Rejected: adding comment handling to each regex, which can't
   tell `"http://x"` from a comment.
2. **A small lexer per language, reusing the scanners' own.** `testscan` already steps over Rust
   strings, raw strings, chars and nested block comments, and JS strings, templates and regex
   literals. Python needs single and triple quotes and `#`. Rejected: a parser dependency, for
   the same reasons as in the earlier audit changes.
3. **One blanked text for every count.** `count_assertions`, `call_text` and `assertion_lines`
   all read it, so direct and helper assertions can't disagree. `call_text` loses its own
   comment regexes. Block comments span lines, so the whole test is blanked before it is split.
4. **`body_key` and `untouched_key` keep comments.** They decide whether a test is the same
   test. Changing them would alter move detection and GATE-081/082.
5. **Both sides use the same rule.** A test whose assertion was already commented out on base
   has the lower count there too, so it isn't reported as weakened.
6. **A new requirement instead of a MODIFIED one.** "Tests that lose or lack assertions are
   reported" is long and was just rewritten for other languages; a separate requirement says
   the one new rule without restating it.

## Risks / Trade-offs

- [Uncommenting a base assertion that never ran] → its count rises, which is never reported.
- [A lexer mistake hides a live assertion] → a false failure, shown with the test's name.
  AUDIT-049 covers the likely cases.
- [A block comment that opens above a test's first line and closes inside it] → only the
  test's own lines are blanked, so its tail is read as code. Rare; the cost is an assertion
  that still counts, as before this change.
- [Python 3.12 f-strings that reuse their own quote inside `{}`, `f"{d["#"]}"`] → text after
  such a `#` on that line is blanked. Rare; assertions before it on the line still count.
