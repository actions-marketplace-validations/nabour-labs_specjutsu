# The run ledger doesn't change the tree hash

## Why

Every ledger record holds a hash of the working tree, and a scenario is proven when a red run
is followed by a pass on a different hash. The hash covers untracked files git doesn't ignore.
In a repository that doesn't ignore `.specjutsu/ledger/` (one that never ran `sj adopt` or
`sj init`), that includes `runs.jsonl`, which every `sj test` appends to. So every run gets a new
hash, and a flaky test that fails and then passes on the same code is reported proven.

Kind: bug

## Current Behaviour

- `.gitignore` doesn't cover `.specjutsu/`. The test for FOO-001 fails while a file outside the
  repository exists. `sj test` fails, the outside file is removed, `sj test` passes, and
  `sj ledger` prints `proven  FOO-001  latest passed`.
- The same happens when the ledger is committed, and when the project is a subfolder of the
  git repository.

## Expected Behaviour

- `sj ledger` prints `open    FOO-001  latest passed`: both runs record the same hash, as they
  already do when the ledger is ignored.

## Unchanged Behaviour

- Uncommitted edits and untracked files still change the hash (LEDGER-004), and computing it
  leaves the index alone (LEDGER-005).
- Red then green with an edit in between is still proven (LEDGER-008).

## Impact

- `crates/sj-core/src/git.rs` (`worktree_tree_hash`), used by `sj test`, `sj gate` and
  `sj coverage map`.
- README.md, site/manual.html, CHANGELOG.md.
