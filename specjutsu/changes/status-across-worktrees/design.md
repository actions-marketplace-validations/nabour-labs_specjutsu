## Context

`sj status` (LOOP-001) reads the open changes and the ledger of the worktree it runs in. The
`sj-finish` skill already tells agents to give each parallel change its own worktree, and
each worktree has its own ledger, so there is no single place that shows all of them.
`sj next --parallel` (LOOP-003) checks independence of tasks inside one change, not between
changes.

## Goals / Non-Goals

**Goals:**
- One command that shows where every parallel change stands, for a person and for the
  orchestrator's status board.
- A mechanical warning when two changes in flight plan to touch the same files.

**Non-Goals:**
- A shared ledger or state file. Each worktree stays the source of truth for its own change.
- Exact glob intersection. The prefix rule can report an overlap that no real path hits
  (`src/*.rs` and `src/notes.md` are reported, though no path matches both); it never misses
  one. A false alarm costs a look; a missed one costs a merge conflict.
- Seeing worktrees of other repositories, or clones that are not worktrees.

## Decisions

- **`sj status --worktrees`, not an orchestrator state file.** The brief allowed either. A flag
  reads the truth from each worktree each time, so it cannot drift, and it is useful without
  the orchestrator. The orchestrator keeps only what git and the ledgers cannot tell it (the
  batch, dependencies, session ids) in its own batch file; see `add-sj-orchestrate`. Rejected:
  a state file the orchestrator writes after each step, which goes stale whenever a feature
  session acts on its own.
- **Worktrees from `git worktree list --porcelain`.** It is git's own record, works from any
  worktree, and names prunable entries. Rejected: scanning sibling folders.
- **Overlap by literal prefix.** Simple, documented, and errs toward reporting. Rejected: full
  glob intersection, which is costly to get right for `**` and character classes and gives no
  benefit at the level of `Files:` lines.
- **Only open changes' `Files:` lines.** That is where each change declares its reach
  (sj-propose). A change still in exploration has no `tasks.md`; the orchestrator compares
  its expected areas itself before proposing, and uses this check once tasks exist.

## Risks / Trade-offs

- [A worktree on a different specjutsu version or spec root] → Each worktree is read with
  its own `specjutsu.toml`; a worktree whose config cannot be read shows the error in its
  block and the rest still print.
- [Slow with many worktrees] → Each worktree costs one status read, the same as `sj status`
  there; batches are capped by the orchestrator's parallel limit.
