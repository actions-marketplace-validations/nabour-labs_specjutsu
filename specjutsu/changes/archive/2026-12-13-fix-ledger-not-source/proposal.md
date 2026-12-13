# specjutsu's own ledger is not an unspecified change

## Why

`sj verify` appends to `.specjutsu/ledger/gain.jsonl`, and `sj test` to
`.specjutsu/ledger/runs.jsonl`. In a repository that doesn't gitignore `.specjutsu/ledger/`
(one that never ran `sj adopt` or `sj init`, which add the ignore line), those files are
untracked and not ignored, so the next `sj verify` or `sj gate` counts them as changed files.
The gate's built-in rule fails closed and treats them as source, so the second `sj verify` of a
clean docs-only branch fails with `unspecified change: .specjutsu/ledger/gain.jsonl`: specjutsu
reports a problem it created itself.

Kind: bug

## Current Behaviour

- In a repository whose `.gitignore` doesn't cover `.specjutsu/`, on a branch that only adds
  `notes.md`, the first `sj verify` prints `verify: ok` and the second prints
  `unspecified change: .specjutsu/ledger/gain.jsonl` and exits 1. `sj gate --base main` fails
  the same way.

## Expected Behaviour

- Both `sj verify` runs print `verify: ok`, and `sj gate --base main` passes: files under the
  root `.specjutsu/ledger/` are specjutsu's own records, non-source like `specjutsu.toml`.

## Unchanged Behaviour

- A file under a nested `.specjutsu/ledger/` folder, such as `src/.specjutsu/ledger/cache.rs`,
  is still source and still needs a scenario or an exemption (as GATE-049 keeps nested agent
  folders source).
- `specjutsu.toml` and the root agent folders stay non-source (GATE-048).

## Impact

- `crates/sj-core/src/gate.rs` (`is_impl_file`).
- README.md, site/manual.html, CHANGELOG.md.
