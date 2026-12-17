# Design

## Context

`gate::run` already scans tests at base and head, links them to scenario IDs, and runs head's
test files against another tree (red-on-base). This change adds the mirror image: an older
commit's test files against head's code.

## Goals / Non-Goals

Goals: deterministic; no false positive for formatting or renames; no cost when tests didn't
change after red.

Non-goals:
- Catching a test that was weak from the start. That is a review question.
- Catching a weakening committed as `test(<ID>)`. It is surfaced (GATE-158), not judged.
- Tests of scenarios this branch doesn't add or modify. `sj audit` covers those.
- `sj verify` and the edit hook. They stay fast; the gate is where this runs.

## Decisions

**Run the old test, don't diff it.** Rejected: failing on any change to the test's text. On
this repository, 64 of 329 `feat(...): green` commits on main changed or removed existing lines
in a `tests/` file, and a sample of them is mostly rustfmt. That check would fire on about one
commit in five. Rejected: `sj audit`'s assertion count, which doesn't move when only an input
changes, as in the reproduction.

Prototyped on a small crate before writing this:

| After `test(TXT-002): red` | Red commit's test on head's code |
| --- | --- |
| correct code, test untouched | not run |
| lazy code, input weakened in `feat` | fails |
| lazy code, input weakened in `chore` | fails |
| test renamed, comment added | passes |
| assertion added | passes |
| function renamed in code and test | doesn't compile |

**Compare with the last `test(<ID>)` commit, not the first red one.** Review findings
legitimately change tests (`test(<ID>): red` again after a finding). Rejected: the first red
commit, which would fail every such branch. The cost is that a cheat committed as `test(...)`
passes, which is why GATE-158 names the commit.

**Won't compile is a failure.** Rejected: a warning. Renaming anything the test calls would
then switch the check off. The honest case costs one `test(<ID>)` commit.

**Overlay test and support files together.** Restoring only the test function would miss an
assertion helper that was emptied (GATE-155). Only the scenario's own tests are selected to run.

## Risks / Trade-offs

- A file shared by several scenarios is restored whole. If another test in it calls an API
  renamed since, the run won't compile and reports `test-changed` for a scenario whose own
  test is fine. The same `test(<ID>)` commit clears it.
- Rust `#[cfg(test)]` tests live in source files and can't be restored without the code.
  They are not checked, and the README and manual say so.
- A replayed test that ends as neither a plain failure nor a build failure (for example a
  module target that ends early) is not flagged.
- A history rewritten to fold the edit into the red commit defeats it, as it defeats any
  check that reads history.
