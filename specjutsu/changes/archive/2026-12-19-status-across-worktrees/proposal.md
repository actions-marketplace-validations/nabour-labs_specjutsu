## Why

Each git worktree has its own `.specjutsu/ledger/` and its own copy of the open changes, so
`sj status` in one worktree cannot see the others. Someone running several changes in
parallel, and the coming `sj-orchestrate` skill, has to `cd` into each worktree to learn where
each one stands, and nothing warns when two changes running at once plan to edit the same
files.

## What Changes

- `sj status --worktrees`: from any worktree of a repository, one block per worktree (path and
  branch) with the usual status line of each open change in it, read from that worktree's own
  spec root and ledger.
- It lists every pair of open changes in different worktrees whose `Files:` globs overlap, so
  two parallel changes that would edit the same files are visible before they collide.
- A worktree whose folder is gone is reported, not fatal.
- `--json` prints the same data.

## Capabilities

### New Capabilities

### Modified Capabilities

- `loop`: `sj status` gains `--worktrees`. The LOOP-001 requirement is unchanged; a new
  requirement is added beside it.

## Impact

- `crates/sj-core/src/agent_loop/` (status), `crates/sj-core/src/git.rs` (worktree list),
  `crates/sj-cli/src/main.rs` (flag).
- Runs `git worktree list --porcelain`; reads other worktrees' files, writes nothing.
- Docs: README (`sj status` section), `site/manual.html`, CHANGELOG.
