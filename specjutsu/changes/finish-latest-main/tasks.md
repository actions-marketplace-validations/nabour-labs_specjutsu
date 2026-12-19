# Tasks

## 1. sj-finish works from the latest default branch
Files: crates/sj-adapters/assets/skills/sj-finish/SKILL.md, crates/sj-adapters/assets/claude/agents/sj-finish.md, adapters/claude/agents/sj-finish.md, crates/sj-adapters/tests/skills.rs, .claude/**, .agents/**
- [ ] 1.1 The worktree starts from the latest default branch (SKILL-065)
- [ ] 1.2 The branch merges the latest default branch before the PR (SKILL-066)
- [ ] 1.3 The subagent updates the branch before it opens a PR (SKILL-067)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 2.1 README and site/manual.html: the finish steps fetch and pull before the worktree and merge the default branch before the PR (no-scenario: docs)
- [ ] 2.2 CHANGELOG `[Unreleased]` → Changed (no-scenario: docs)
