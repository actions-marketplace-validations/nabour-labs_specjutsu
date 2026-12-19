## ADDED Requirements

### Requirement: sj-finish creates a worktree from the latest default branch
Before creating a change's worktree, `sj-finish` SHALL say to run `git fetch origin`, then
`git pull --ff-only` on the default branch in the main checkout, and to branch the worktree from
`origin/<default>`. When the pull fails it SHALL say to stop and tell the user rather than force it.

#### Scenario: SKILL-065 The worktree starts from the latest default branch
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its branch-per-change section names `git fetch origin`, `git pull --ff-only` and `git worktree add ../<repo>-<change> -b spec/<change> origin/<default>`, and says to stop and tell the user when the pull fails

### Requirement: sj-finish brings the branch up to date before the PR
Before pushing and opening the PR, `sj-finish` SHALL say to run `git fetch origin`, merge
`origin/<default>` into the change's branch, settle any conflict and run `sj verify <change>`
again, going on to the push only on `verify: ok`. It SHALL say to merge rather than rebase so the
pushed branch never needs `--force`.

#### Scenario: SKILL-066 The branch merges the latest default branch before the PR
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its PR section names `git fetch origin`, `git merge origin/<default>` and `sj verify <change>` after the merge, says only `verify: ok` goes on to the push, and says to merge rather than rebase

#### Scenario: SKILL-067 The sj-finish subagent updates the branch before it opens a PR
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says that before opening a PR it runs `git fetch origin`, merges `origin/<default>` and runs `sj verify` again, and that it stops and reports a conflict it cannot settle without changing behaviour
