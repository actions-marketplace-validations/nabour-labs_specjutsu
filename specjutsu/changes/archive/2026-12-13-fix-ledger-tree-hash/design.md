## Context

`worktree_tree_hash` copies the index, runs `git add -A` on the copy and writes the tree.
`ledger::report` and `Ledger::why_unproven_on_base` compare the hashes to tell "the code changed"
from "the same code ran twice". CI is unaffected: `sj gate` runs the tests on base itself.

## Goals / Non-Goals

**Goals:** two runs on the same code record the same hash, whether or not the ledger is ignored.

**Non-Goals:** `.specjutsu/coverage-map.json`, which may affect `sj coverage map`'s up-to-date
check; correcting hashes already recorded.

## Decisions

- **Remove the project's `.specjutsu/ledger/` from the temporary index before writing the
  tree.** This covers an untracked and a committed ledger alike. An `:(exclude)` pathspec on
  `git add` would keep a committed ledger's index entry, so staging or committing it would
  still change the hash.
- The path is relative to the project root, not the git top level, so a project in a subfolder
  is covered.
- Alternatives considered:
  - *Compare trees without the ledger in `ledger::report`*: needs git in a pure function, and
    every other consumer would need the same.
  - *Add the ignore line when `sj test` first writes the ledger*: changes a user's tracked file
    as a side effect of running tests.

## Risks / Trade-offs

- [Hashes recorded before the fix differ from new ones] -> only in repositories that don't
  ignore the ledger, where those hashes were already unreliable. Where it is ignored, hashes
  don't change.
