# Design

## Context

`sj hook git pre-commit` runs `hook::decide_untraced` for each staged path, which judges against
`next::pick`'s task. The ledger, the `[keep]` and merge-base exemptions, modes, project lookup and
the merge/rebase/cherry-pick skip all exist and are reused. Only the source of the scenario IDs
changes.

## Goals / Non-Goals

Goals: judge a `feat`/`fix` commit by the scenarios it names; keep every other commit's behaviour.

Non-goals:
- Proving the red run came before the code, or is recent. That stays with `sj gate`.
- Stopping a deliberate bypass (`--no-verify`, or a message with no ID).

## Decisions

- **One check, in `commit-msg`.** Rejected: keeping the pre-commit check and adding a commit-msg
  one beside it. The pre-commit check would still refuse a correct commit for task 1.2 before
  the message is ever read.
- **The named IDs replace the active task's.** Rejected: requiring both, which keeps the false
  block.
- **Scope grammar is strict.** The whole scope must be a comma-separated list of IDs or ranges.
  Rejected: picking IDs out of free text, which would read `fix(UTF-8):` or a mention in the
  subject as a claim about a scenario.
- **An ID counts only if its prefix is used by a scenario.** A known prefix with an unknown number
  is a typo and is refused; an unknown prefix (`UTF-8`) falls back to the active task.
- **Move the block, don't install two.** Rejected: leaving a pre-commit block that goes quiet when
  a commit-msg block exists, which makes each hook's behaviour depend on the other file.
- **Never leave a repository with no check.** If `commit-msg` can't take the block, the existing
  pre-commit block stays where it is.
- **`core.hooksPath` users are not migrated.** Their hook files aren't ours. The pre-commit command
  keeps its behaviour, and the printed line tells them what to replace it with.

## Risks / Trade-offs

- Git runs `commit-msg` in some cases where it does not run `pre-commit` (a clean `git merge` is
  one). ADAPT-097 runs a real merge so the skip is proven against git, not against a marker file
  a test created.
- The hooks folder is shared by all worktrees. After migration, a worktree using an older `sj`
  without the `commit-msg` event gets the block's "commit not checked" warning.
- A refused commit is refused after the message was typed. Git keeps it in `COMMIT_EDITMSG`.
