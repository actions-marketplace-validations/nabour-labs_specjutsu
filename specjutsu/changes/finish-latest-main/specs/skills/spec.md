## ADDED Requirements

### Requirement: sj-finish creates a worktree from the latest default branch
Before creating a change's worktree, `sj-finish` SHALL say to run `git fetch origin`, then, when
the main checkout is on the default branch, `git pull --ff-only` there (when it is on another
branch, `git fetch origin <default>:<default>` instead), and to branch the worktree from
`origin/<default>`. When the pull fails it SHALL say to stop and tell the user rather than force it.

#### Scenario: SKILL-065 The worktree starts from the latest default branch
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its branch-per-change section names `git fetch origin`, `git pull --ff-only`, `git fetch origin <default>:<default>` for a main checkout on another branch, and `git worktree add ../<repo>-<change> -b spec/<change> origin/<default>`, and says to stop and tell the user when the pull fails

### Requirement: sj-finish verifies the change against the latest default branch
Step 1 of `sj-finish` SHALL say to run `git fetch origin` and `git merge origin/<default>` into the
change's branch before `sj verify <change>`, so verify checks the merged result while the change is
still open. A conflict in scenarios or IDs (an ID already taken on the default branch) SHALL go back
through `sj-propose`; any other conflict the merge cannot settle SHALL be asked about, not guessed.
It SHALL say to merge rather than rebase so the pushed branch never needs `--force`.

#### Scenario: SKILL-066 The branch merges the latest default branch before verify
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its verify section names `git fetch origin` and `git merge origin/<default>` before `sj verify <change>`, sends a scenario or ID conflict to `sj-propose`, says to ask about a conflict it cannot settle, and says to merge rather than rebase

### Requirement: sj-finish checks the default branch again right before the push
Right before pushing, `sj-finish` SHALL say to run `git fetch origin` again and, when
`origin/<default>` has new commits, merge it and run `sj spec validate` and
`sj gate --base origin/<default>`, going on to the push only when both pass.

#### Scenario: SKILL-068 The default branch is fetched again before the push
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its PR section names `git fetch origin`, `git merge origin/<default>`, `sj spec validate` and `sj gate --base origin/<default>` before the push, and says to push only when both pass

### Requirement: The sj-finish subagent updates the branch before it opens a PR
The `sj-finish` subagent SHALL say that before opening a PR it runs `git fetch origin`, merges
`origin/<default>`, and runs `sj spec validate` and `sj gate --base origin/<default>`, and that it
stops and reports a conflict it cannot settle without changing behaviour.

#### Scenario: SKILL-069 The sj-finish subagent updates the branch before it opens a PR
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says that before opening a PR it runs `git fetch origin`, merges `origin/<default>` and runs `sj spec validate` and `sj gate --base origin/<default>`, and that it stops and reports a conflict it cannot settle without changing behaviour
