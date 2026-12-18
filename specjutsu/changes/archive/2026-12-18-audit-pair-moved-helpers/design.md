## Context

`audit::check_helpers` pairs each head helper `(file, name)` with a base count. With no base
helper of that name in the same file it falls back to the most-asserting base helper of that name
in a file the head no longer defines. Git is asked for changed files with `--no-renames`, so the
audit has no rename information.

## Goals / Non-Goals

- Goal: a pure rename of many files raises no `weakened-test` on helpers, and a rename that also
  loosens one helper is still reported.
- Non-goal: detecting moves between files git does not see as renames (below its similarity
  threshold); those keep the by-name fallback.

## Decisions

- **Ask git for renames** (`git diff -M --name-status -z`, new path to old path) and pass the map to
  `check_helpers`. Rejected: pairing by identical helper body, which needs body text in
  `HelperCounts` and misses a helper that was also edited; a rename pairs the file, whatever
  the edit.
- **A rename pairs only when the old file has a helper of that name**; otherwise the existing
  fallback applies, so a helper added to a renamed file is still handled as today.
- **Similarity threshold** is git's default (50%). A file rewritten below it is not a rename and
  falls back to the name comparison.

## Risks / Trade-offs

- Two files renamed onto each other's old paths in one change are paired by git; fine.
- Untracked new files are not in `git diff`, so a rename that is not yet staged is not seen. The
  gate runs on committed changes, and the by-name fallback still applies to an unstaged one.
