## Context

`count_assertions` (`crates/sj-core/src/audit.rs`) runs a per-language regex over a test's own
text, plus a `\b<name>\s*[!(]` match per `[audit] assert_helpers` entry. `AuditTest::from` has
the whole file content, so same-file helpers are in reach without new I/O. The scanners already
find body ends: `rust_body_end` (Rust), `block_end` (Python), and the JS tokenizer with
`matching_parens`.

## Goals / Non-Goals

**Goals:**
- A test that asserts only through a same-file helper passes the audit (AUDIT-030..032).
- `weakened-test` still catches dropped helper calls and weakened helpers, without one edit
  producing a finding per caller (AUDIT-033, AUDIT-034).

**Non-Goals:**
- Following helpers into other files or modules. `assert_helpers` covers those; the fix line
  now says so.
- Proving that a helper's assertion runs (one behind `if false` counts, as it does inline today).
- Resolving shadowing or overloads: helpers are matched by name within the file.

## Decisions

1. **Helpers are found per file, transitively, before tests are counted.** A new
   `testscan::functions(file, content) -> Vec<FnDef { name, line, end_line }>` lists every
   function definition with its extent (Rust `fn` at any indent, Python `def` at any depth, JS/TS
   `function name(` and `const|let|var name = (…) =>` / `= function`). Functions that are tests
   (same file and line as a `TestFn`) are left out. Each remaining function's direct count is
   `count_assertions` over its text after its own name (so a one-line helper keeps its body, and the name does not match itself). Then a fixed point: a function
   that calls a helper becomes a helper, until nothing changes. Cycles end because the set only
   grows. Rejected: one level only. A helper that delegates (`check_all` → `check`) is common and
   would still be flagged.

2. **A call counts one assertion.** Calls are matched as `\b<name>\s*(?:::<[^>]*>\s*)?\(` not
   preceded by `.`, plus Python `self.<name>(`. Rejected: adding the helper's own count per call.
   A weakened helper would then report every caller, N findings for one edit, and a test's count
   would change when someone else edits the helper.

3. **Callers count against the union of base and head helpers.** For a file present on both
   sides, a name is a helper if it is one at base or at head. So a helper that stops asserting
   does not lower its callers' counts (no per-caller noise); it is reported once itself.
   A call counts on a side only if that side's file still defines a function of that name, so
   deleting a helper (and importing a non-asserting function of the same name) weakens its
   callers (AUDIT-035). Rejected: per-side helper sets, which turn one helper edit into a
   finding on every caller.

4. **Helpers are checked for weakening like tests.** `scan_side` returns helpers alongside
   tests; `check_tests` compares a helper present at base and head by `(file, name)` and reports
   `weakened-test <file> › <helper>` when its count (direct asserts plus helper calls) drops. It
   reuses the `weakened-test` kind so `Specjutsu-Allow:` trailers and the fix line work
   unchanged. Helpers are never reported as `assertion-free-test` or `removed-test`: they are not
   tests. Rejected: a new `weakened-helper` kind, which needs its own hint, allow rules and docs
   for no gain in what the user does about it.

5. **The fix line names `assert_helpers`.** `hint("assertion-free-test")` becomes
   `assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers``.
   Rejected: `sj adopt` scanning for helpers to suggest; out of scope here.

6. **`assert_helpers` entries also count inside helper bodies.** A same-file helper that calls a
   configured helper is itself a helper.

7. **A moved or renamed test is compared by body.** Its unchanged body no longer implies
   unchanged assertions, since its helper may have changed. The same-file match comes first, so
   renaming a test is not compared with a lookalike in another file; otherwise the match with the
   most assertions is used, which can only over-report. Rejected for now: matching moved
   helpers too, which needs a rule for which base file a helper came from and must not report a
   loss to zero twice. See the moved-helper risk below.

8. **`Type::name(` needs an `impl` for that type in the file.** A fixture constructor that
   asserts would otherwise make every `Vec::new()` an assertion. Rejected: never following
   associated functions, which would flag tests that assert through `Fx::check(`.

## Risks / Trade-offs

- [A function name shared with an unrelated call, e.g. a helper `len` and `v.len()`] → calls
  after `.` don't match; a free function call with the same name as a helper would count. Rare
  in test files; the cost is a missed `assertion-free-test`, not a false failure.
- [A helper defined in a `#[cfg(test)] mod` of a source file] → it is in the same file as its
  tests, so it is followed. Intended.
- [Tests that passed only because the audit didn't see their helper now count calls] → their
  base count rises too (both sides use the same rules), so no spurious `weakened-test` appears
  the first time a branch is audited with the new rules.
- [Two functions with the same name in one file] → their counts are added together, so an
  assertion moved from one to the other is not reported.
- [A helper moved to another file that loses some, but not all, of its assertions] → not
  reported: helpers are compared within one file, and its callers still count one per call.
  `main` does not report it either. A loss to zero is reported on the callers (AUDIT-036).
- [A helper call in a comment after code, `foo(); // check(1)`, or a JS method named like a
  helper] → still counts, as a direct assertion in a comment does today.
- [Type arguments holding a function type or nested two deep, `check<() => void>(f)`] → the
  call is not counted: a false failure, never a false pass.
- [Cost] → one extra regex pass per function per file; files are already in memory.
