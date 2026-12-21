# Feature done and end of the batch

The orchestrator follows these steps from `SKILL.md`.

## Feature done

1. Check the PR merged (`gh pr view --json state`) and pull the default branch.
2. Run `sj-retro` on the change.
3. If `usage = true`, follow `usage.md`: `sj usage --json --session`, with `--branch` for
   each branch the `DONE` message names.
4. Archive the session (`archive_session`).
5. If `git worktree list` still shows its worktree: `git worktree remove <path>`,
   `git worktree prune`.
6. Delete its branches: `git branch -D` (`-d` refuses after a squash), and remotely if
   still there.
7. Run `sj ids release <change>`, mark it finished and run `sj status --worktrees`. Send go
   to each held feature no `overlap` line names now, unless its change still has a
   `no Files:` line. Start the next ready feature.

## End of the batch

When every feature is done, if `usage = true`, record your usage per `usage.md`
(`sj usage --session`). Show the user's to-dos, tell them to start a fresh orchestrator
session for each batch (every event re-reads the conversation), then stop.
<!-- specjutsu:generated f367b24c20cf9bc1 -->
