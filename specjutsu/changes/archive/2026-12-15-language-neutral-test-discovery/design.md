## Context

`Placer::place` (`crates/sj-core/src/testscan/mod.rs`) picks a scanner for each test file.
For a `junit` suite it chooses by extension among `scan_rust`, `scan_python` and `scan_js`,
and returns `Place::None` for anything else, so the file yields no tests. Running, the
report join (`match_cases`) and red-on-base already work for any language once tests exist:
for `Runner::Junit` a case matches a traced test by its leaf name when the report gives no
file. `sj adopt` only looks for `package.json`, `pyproject.toml` and a root `Cargo.toml`.

## Goals / Non-Goals

**Goals:**
- A `*_test.go` (or Ruby, Kotlin, Lua, …) file in a `junit` suite contributes linked tests.
- A user can teach the reader a language's test syntax with one regex, no code.
- `sj adopt` gives Go, Ruby and JVM packages a suite instead of leaving them out, and
  `sj doctor` says what is left to fill in.

**Non-Goals:**
- Linking tests from names in a JUnit report. `sj trace`, `sj test <ID>` and the gate pick
  tests from source before anything runs; report-only links need stored reports and
  whole-suite runs filtered by ID. That is its own change.
- Dedicated readers (skip markers, property tests, nested groups) for new languages.
- Guessing a real `command` for each language (`gotestsum`, `rspec`, Gradle): the right one
  depends on the project, so adopt writes a placeholder.
- Refusing to run a placeholder suite: the placeholder command fails on its own, and
  `sj doctor` names the cause.

## Decisions

- **Fallback only inside `junit` suites.** Built-in runners keep their dedicated readers
  and keep skipping foreign extensions. Rejected: a fallback for every runner, which would
  read e.g. `.json` fixtures matched by a cargo `**/*.rs`-style glob mistake as tests.
- **Tests are lines matched by a pattern; only those carrying an ID are reported.** The
  default pattern matches `func|fun|def|fn|function NAME`, which in a Go test file also
  matches helpers. Reporting only ID-carrying matches keeps helpers out of the trace.
  Rejected: reporting every match, which floods trace and `sj spec infer` with helpers;
  and a per-language default table, which is the dedicated-reader work this change avoids.
  Trade-off: unlinked tests in these languages are not listed (see Risks).
- **Comment marker is ignored.** A `spec:` line is any line whose first non-space
  characters are a run of `/`, `#`, `-` or `;` followed by `spec:`. Rejected: a per-extension
  marker table, which needs updating for every language.
- **Same linking rule as the Rust reader.** A comment links the next test only across blank,
  comment and annotation lines, so a stray comment never links a far test.
- **An annotation line holds only annotations** (`@…(…)`, `[…]`, `#[…]`, brackets balanced
  outside quotes). `@Test private fun a()` is a declaration the default pattern misses; skipping
  it would link its ID to the next function. Breaking the link leaves the ID untested, which is
  visible. Cost: Elixir's `@tag :slow` between a comment and its test also breaks the link.
- **`test_pattern` is per suite and junit-only**, validated at load (compiles, exactly one
  capture group), mirroring how `report` is junit-only. Rejected: a project-wide setting,
  since one repo can hold several languages in several suites.
- **Name IDs need capitals.** A name segment's closing run of capital letters followed by a
  number segment (`TestPAY_005_x` → PAY-005), or a literal `ABC-123` token (an RSpec title
  `PAY-004 refunds`). Rejected: reusing `ids_in_name`, which turns lowercase helpers such as
  `helper_v_2` into V-2 and reports them as tests; and filtering by the prefixes the specs use,
  which would need the spec set inside the scanner.
- **Body extent without parsing.** A generic test runs to the line before the next pattern
  match (trailing blank, comment and annotation lines dropped) or the end of the file, so
  audit counts its assertions and the untouched-test key sees its body. Rejected: brace
  counting, which fails for Ruby, Lua and Python-like languages.
- **Audit assertions for other languages** use one generic pattern (`expect`, `assert*`,
  `should*`, Go's `t.Error*`/`t.Fatal*`/`t.Fail*`) for files outside Rust, Python and JS/TS.
  Without it every Go `t.Errorf` test would fail the gate as assertion-free. `[audit]
  assert_helpers` still covers anything else.
- **Adopt placeholders are fixed strings** (`TODO: a command that writes a JUnit report`,
  `TODO-junit.xml`) so `sj doctor` recognises them exactly and the config still loads
  (junit requires `command` and `report`). Rejected: leaving them empty, which fails config
  validation and breaks every command.

## Risks / Trade-offs

- [Unlinked tests in generic languages are invisible] → `sj spec infer` cannot draft from
  them. Acceptable for now; a user can add `spec:` comments, and dedicated readers can come
  later.
- [Multi-line block comments (KDoc included) between a `spec:` line and its test break the link] →
  documented; put the `spec:` line directly above the test.
- [Default pattern misses a language's test syntax, e.g. C# `public void X()`] → documented
  `test_pattern` examples for C#, RSpec and JUnit-style Java.
- [A named function nested in a generic test ends its body; the last test in a file runs to
  its end] → documented; brace or indent tracking would break Ruby and Lua.
- [Go `panic(...)` is not counted as an assertion] → documented; list it in `assert_helpers`.
- [The default pattern finds no Java method] → adopt prints a `java:` note for JVM packages;
  a Java default would need modifiers and return types, which also match helpers.
- [Gradle/Maven globs only cover `src/test`] → documented; the user widens `tests` for other layouts.
