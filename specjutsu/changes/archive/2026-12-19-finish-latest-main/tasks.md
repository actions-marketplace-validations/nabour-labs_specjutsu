# Tasks

## 1. sj-finish works from the latest default branch
Files: crates/sj-adapters/assets/skills/sj-finish/SKILL.md, crates/sj-adapters/assets/claude/agents/sj-finish.md, adapters/claude/agents/sj-finish.md, crates/sj-adapters/tests/skills.rs, .claude/**, .agents/**
- [x] 1.1 The worktree starts from the latest default branch (SKILL-065)
- [x] 1.2 The branch merges the latest default branch before verify (SKILL-066)
- [x] 1.3 The subagent updates the branch before it opens a PR (SKILL-069)
- [x] 1.4 The default branch is fetched again before the push (SKILL-068)
- [x] 1.5 Review fixes: pull only on the default branch, conflict rules, the subagent's checks (SKILL-065, SKILL-066, SKILL-069)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [x] 2.1 README and site/manual.html: the finish steps fetch and pull before the worktree and merge the default branch before the PR (no-scenario: docs)
- [x] 2.2 CHANGELOG `[Unreleased]` → Changed (no-scenario: docs)
