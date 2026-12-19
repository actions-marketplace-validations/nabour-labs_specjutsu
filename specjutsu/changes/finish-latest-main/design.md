## Context

`sj-finish/SKILL.md` holds the branch-per-change steps and the PR steps; the `sj-finish` subagent
(`crates/sj-adapters/assets/claude/agents/sj-finish.md`) does the mechanical PR work. Skill
behaviour is pinned by text checks in `crates/sj-adapters/tests/skills.rs`. The body limit is
6,000 bytes; `sj-finish` is at about 4,100.

## Goals / Non-Goals

**Goals:** the worktree and the PR always start from the latest default branch.

**Non-Goals:** a CLI check that the branch is up to date (the gate already runs against the base);
changing where `sj-feature` or the orchestrator create worktrees (they follow `sj-finish`).

## Decisions

- **Merge, not rebase, before the PR.** A merge keeps the pushed history, so no `--force` and no new
  ask for one (SKILL-062). Rejected: rebase, which rewrites a branch that may already be pushed.
- **`git pull --ff-only` in the main checkout.** It never creates a merge commit on the default
  branch; a failure means local work or a diverged history, which is the user's to settle.
  Rejected: `git pull` with its default strategy, which may merge silently.
- **Branch from `origin/<default>`, not the local branch.** Right after the fetch it is the latest,
  even when the pull was skipped.
- **Verify again after the merge.** The merged base may break a scenario or take an ID; `sj verify`
  says so before the push.

## Risks / Trade-offs

- [A repository with no `origin` remote] → the steps name `origin`; a project with another remote
  name adapts the command, as with the default branch name.
