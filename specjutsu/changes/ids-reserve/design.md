## Context

Next IDs come from `crate::ids::highest_numbers(spec_root)`, which reads the current worktree's spec
root only. `sj spec new` refuses an existing name only in that folder. The gate catches an ID clash
when both changes reach the base (`gate_id_clash`), after the work is done. `sj status --worktrees`
(change `status-across-worktrees`) already walks `git worktree list` to read each worktree's spec
root; this change reuses that walk.

## Goals / Non-Goals

**Goals:** no two worktrees get the same number from `sj`; no two worktrees open a change with the
same name; the orchestrator hands each feature its numbers before it starts.

**Non-Goals:** changes that exist only on a remote branch or in a cloud session with no local
worktree. The gate's ID-clash check still catches those at merge.

## Decisions

- **One shared folder in the main worktree.** `.specjutsu/` of the first `git worktree list` entry
  holds `ids.json`. `sj-orchestrate` already keeps its batch record in `.specjutsu/orchestrate/`
  there. Rejected: the git common dir (`.git/specjutsu/`), which tools and backups treat as git's
  own; each worktree's own `.specjutsu/`, which is not shared.
- **Self-ignoring folder.** sj writes `.specjutsu/.gitignore` with `*` rather than editing the
  project's `.gitignore`, a tracked file.
- **Reservations plus a scan.** Next IDs are the highest of every worktree's specs and open changes
  and every reservation, plus one. The scan covers changes already written; reservations cover the
  gap between "the orchestrator starts it" and "its specs exist". Rejected: either alone.
- **Lock by exclusive create.** A writer creates `.specjutsu/ids.lock` with create-new, retries for
  up to 5 s, writes `ids.json` through a temporary file and a rename, then removes the lock. A lock
  older than 60 s is stale. Works the same on Windows, macOS and Linux with no new crate. Rejected:
  OS file locks, which differ by platform.
- **`ids.json` format.** `{v: 1, reservations: [{change, prefix, from, to, at}]}`; fields are only
  added.
- **The orchestrator guesses the counts.** It reserves from the expected files and the feature's
  description, generously; unused numbers are released at "Feature done" and by `sj spec archive`.

## Risks / Trade-offs

- [A stale lock after a crash] → 60 s staleness; the message names the lock file.
- [A reservation outlives its change] → `sj ids release`; archive releases automatically.
