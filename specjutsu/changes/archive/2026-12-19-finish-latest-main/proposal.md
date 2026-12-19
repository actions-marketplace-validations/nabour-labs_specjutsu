## Why

`sj-finish` creates a change's worktree with `git worktree add ../<repo>-<change> -b spec/<change>`,
which branches from whatever the current checkout happens to hold, and opens the PR without
looking at the default branch again. A worktree started from a stale checkout, or a PR opened
after the default branch moved, carries old code: the PR shows conflicts or CI runs against a
base the work never saw, and changes started in parallel take scenario IDs another change already
merged.

The chain should always work against the latest default branch: fetch and pull it before creating
the worktree, and fetch and merge it into the branch before opening the PR.

## What Changes

- `sj-finish`, before creating a worktree: `git fetch origin`, `git pull --ff-only` on the default
  branch in the main checkout when it is checked out there (otherwise
  `git fetch origin <default>:<default>`), and branch from `origin/<default>`. When the pull fails (local
  changes, diverged history), stop and tell the user rather than forcing it.
- `sj-finish` step 1: `git fetch origin` and merge `origin/<default>` into the change's branch
  before `sj verify <change>`, so verify checks the merged result while the change is still open
  (it is archived in step 2). Scenario or ID conflicts go back through `sj-propose`; others the
  merge cannot settle are asked about. Merge rather than rebase, so no `--force` is needed.
- `sj-finish`, right before the push: fetch again; when the default branch moved, merge it and run
  `sj spec validate` and `sj gate --base origin/<default>` (both work after the archive).
- The `sj-finish` subagent fetches, merges and runs `sj spec validate` and `sj gate` before it opens a PR, and stops and reports a conflict it
  cannot settle without changing behaviour.
- README, `site/manual.html` and CHANGELOG describe the steps.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: sj-finish and the sj-finish subagent work from the latest default branch.

## Impact

- `crates/sj-adapters/assets/skills/sj-finish/SKILL.md`,
  `crates/sj-adapters/assets/claude/agents/sj-finish.md` and its copy in `adapters/claude/agents/`;
  the installed copies follow from `sj update`.
- `crates/sj-adapters/tests/skills.rs`: text checks. No code or dependency changes.
