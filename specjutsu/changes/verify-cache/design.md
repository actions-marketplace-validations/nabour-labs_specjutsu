## Context

`sj verify` calls `run::run_tests` for each scenario of the change and records every run in
the ledger with the work tree's hash (`Git::worktree_tree_hash`: tracked and untracked files,
specjutsu's own files left out). Builds are already cached by the runners; the cost of a
repeat verify on the same tree is running the tests again.

## Goals / Non-Goals

**Goals:**
- A repeat `sj verify` on an unchanged tree runs no scenario test.
- Every problem line names its fix, so the `sj-verify` skill can drop its table.

**Non-Goals:**
- Caching the build check (`build_failed_files`): Cargo already skips unchanged builds.
- Caching in `sj gate` or `sj test`: CI and an explicit `sj test` always run.

## Decisions

- **Key the reuse on the ledger's tree hash, not on HEAD.** HEAD misses uncommitted edits;
  the tree hash already covers them and is what the ledger proves against. Rejected: a
  separate cache file keyed by HEAD and a dirty flag.
- **Reuse only a passing run that ran every linked test.** A failing run is cheap to repeat
  and its output is what the agent needs; a run of another scenario that shared one test
  says nothing about the rest. Rejected: reusing the latest record per test, which would mix
  runs.
- **Spec Markdown doesn't invalidate a run.** `sj task done`, `sj spec archive` and spec edits
  change only Markdown under the spec root, which no test reads, so a run whose tree differs
  from the current one only there is still reused (`git diff-tree` between the two trees).
  Linked tests are matched again each time, so a scenario that gains a test is re-run.
  Rejected: leaving the spec root out of the ledger's tree hash, which would change what the
  red-before-green proof compares.
- **Hash the tree once per verify.** One `git write-tree` against a temporary index, shared by
  every scenario check.
- **Fix texts live next to the problem constructors in `verify.rs`.** Rejected: a lookup table
  in the CLI, which `--json` would miss.

## Risks / Trade-offs

- [A test that depends on something outside the tree, such as an environment variable or
  network, could pass from cache when it would now fail] -> `--fresh`, and CI's gate always
  runs every test.
- [Git-ignored inputs, such as a `.env` file or a downloaded fixture, are not in the tree
  hash, so changing one doesn't invalidate a cached run] -> `--fresh`; CI runs every test.
- [A property test with a random seed could find a counterexample on another run of the same
  tree; reuse skips that extra sample] -> a cached run never hides a failure it recorded, the
  gate in CI runs every property test again, and `--fresh` re-runs locally.
- [A linked test that is skipped or ignored never has a passing record] -> its scenario is
  never cached; that costs a run, not correctness.
- [A test that reads the spec root's Markdown could change result while a cached run is
  reused] -> rare outside specjutsu itself; `--fresh`, and CI's gate runs every test.
