## Context

`explain-gate-failures` added `gate::unspecified_hint()`, printed as a `fix:` line by the gate,
`sj verify` and the PR comment. `non_source` already removes files from "unspecified change"
(via `Classifier.never`), but it is merged with suite test and support globs, so the gate can't
tell which files the project chose to exclude.

This change replaces an earlier draft (branch `gate-non-source-feedback`, never merged) whose
hint and Action-log work `explain-gate-failures` already shipped. Its excluded-files code is
carried over.

## Goals / Non-Goals

Goals: make `non_source` discoverable from the failure, and make its effect visible.

Non-goals: a new config key; making `Files:` lines in tasks override `non_source`; `sj adopt`
defaults (separate change).

## Decisions

- **Extend the existing hint, don't add a second one.** One `fix:` line, reused by verify and
  the comment, so LOOP-090 and CI-018 keep holding. Rejected: a separate `hint` line.
- **Qualify `non_source` in the hint** ("for files with no behaviour to test"), since the hint
  also fires for real source like `src/lib.rs`. Rejected: offering `non_source` unqualified.
- **Reuse `non_source`, don't add `[gate].exclude`.** Same meaning, already shipped.
- **Keep the `non_source` globset separate in `Classifier`**, so only project-chosen exclusions
  are reported. Rejected: listing every non-impl file, which would flood output with docs and
  tests.
- **List paths, not only a count.** The point of the line is that a reviewer sees what was
  excluded; the list is bounded by the diff, and the markdown body is truncated at 60,000 bytes.

## Risks / Trade-offs

- A broad `non_source` (`**/*.ts`) still hides real code; the info line makes it visible but
  doesn't stop it. Review of `specjutsu.toml` is the control.
- The `fix:` line grows by one clause.
