## Context

`git.changed_files` lists files that differ from the merge base plus untracked, non-ignored
files. `is_impl_file` is fail-closed: anything not recognised as a test, spec, doc, metadata,
tool config or manifest is source. `specjutsu.toml` is recognised; the ledger specjutsu writes
next to it is not. `sj adopt` and `sj init` add `.specjutsu/ledger/` to `.gitignore`
(`config::ignore_ledger`), which hides the bug in adopted repositories.

## Goals / Non-Goals

**Goals:** `sj verify` and `sj gate` never report specjutsu's own ledger files as an
unspecified change.

**Non-Goals:** changing where the ledger is written, or adding the ignore line on the fly.

## Decisions

- **Classify the root `.specjutsu/ledger/` as non-source in the built-in rule**, next to
  `specjutsu.toml`. The files are written by `sj` itself, never by the change's author, so
  they can't carry behaviour that needs a scenario. Every consumer of the classifier (gate,
  verify, `sj watch`, the PR comment) gets the fix at once.
- Alternatives considered:
  - *Don't write `gain.jsonl` when the ledger isn't ignored* (as LEDGER-020 does for the
    red-on-base records): fixes `sj verify` but loses gain records in every unadopted repo,
    and leaves `runs.jsonl` from `sj test` failing the same way.
  - *Drop the paths in `git.changed_files`*: hides them from every caller of a general git
    helper, which is the wrong layer.
  - *All of `.specjutsu/`*: wider than needed; only `ledger/` is written by specjutsu, so
    anything else a user puts there stays fail-closed.
- Root only, like `specjutsu.toml` and the agent folders: a nested `.specjutsu/ledger/` stays
  source (GATE-096).

## Risks / Trade-offs

- [A user commits product code under `.specjutsu/ledger/`] -> unlikely; that folder is
  specjutsu's by name, and the rule matches only the root folder.
