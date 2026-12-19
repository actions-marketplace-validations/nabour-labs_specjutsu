## Why

Each worktree works out its next free scenario number from the spec folder it can see, so changes
started in parallel take the same IDs. It has happened twice in two days: commit `5c85314`
("renumber, main took GATE-124..133"), and PR #197, whose SKILL-067 had to become SKILL-069 when
#195 merged first. `sj-orchestrate` now runs features in parallel on purpose, so this will happen on
most batches. Change names collide the same way: `sj spec new` checks only the current worktree.

## What Changes

- New local folder `.specjutsu/` in the main worktree, shared by every worktree. sj writes
  `.specjutsu/.gitignore` holding `*` the first time it writes there, so it is never committed.
- New `sj ids reserve <change> <PREFIX> <n>` and `sj ids release <change>`: reserve scenario numbers
  for a change in `.specjutsu/ids.json` before its specs are written. `sj spec archive` releases the
  change's reservations.
- The next free IDs that `sj spec new` and `sj instructions` print count the open changes of every
  worktree and every reservation. A change's own reservation is offered first.
- `sj spec new` refuses a change name already open in another worktree.
- `sj-orchestrate` reserves each feature's IDs before it starts the session, puts them in the
  brief, and releases them when the feature is done.
- README, `site/manual.html`, `docs/` and CHANGELOG describe the commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ids`: reservations, and next IDs across worktrees.
- `authoring`: `sj spec new` refuses a name open in another worktree.
- `skills`: sj-orchestrate reserves and releases IDs.

## Impact

- `crates/sj-core`: `ids` (reservations, highest numbers across worktrees), a local-folder helper
  next to `git` (main worktree, `.gitignore`), `authoring` (spec new, archive).
- `crates/sj-cli`: `ids reserve|release`.
- `skills/sj-orchestrate/` SKILL.md and feature-brief.md.
- No new dependencies. Reads other worktrees' spec folders through `git worktree list`; writes only
  `.specjutsu/ids.json`, its lock and `.specjutsu/.gitignore`.
