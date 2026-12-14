# The coverage map is specjutsu's own file

## Why

`sj coverage map` writes `.specjutsu/coverage-map.json`. `sj adopt` and `sj init` gitignore only
`.specjutsu/ledger/`, so the map is an untracked file even in an adopted repository. It then
changes the tree hash that says whether the map is up to date, and the gate counts it as source.

Kind: bug

## Current Behaviour

With `.specjutsu/ledger/` as the only specjutsu line in `.gitignore`:

- `sj coverage map` run twice with no edit runs every scenario's tests twice. It never prints
  `coverage map up to date`.
- On a branch that only adds `notes.md`, in a project whose root package has `sources = ["**"]`,
  `sj verify` and `sj gate --base main` fail with
  `unspecified change: .specjutsu/coverage-map.json`.

## Expected Behaviour

- The second `sj coverage map` runs no test and prints `coverage map up to date`.
- `sj verify` prints `verify: ok` and the gate passes.

## Unchanged Behaviour

- An edit to a source file still makes the map out of date (DRIFT-014).
- Any other file under `.specjutsu/`, and a `coverage-map.json` elsewhere, is still source
  (GATE-098).

## Impact

- `crates/sj-core/src/config.rs`, `git.rs` (`worktree_tree_hash`), `gate.rs` (`is_impl_file`).
- README.md, site/manual.html, CHANGELOG.md.
