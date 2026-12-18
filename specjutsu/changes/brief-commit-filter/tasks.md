# Tasks

## 1. Brief commits
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/tests/**
- [x] 1.1 A spec commit is not a task's commit (LOOP-155)
- [ ] 1.2 A re-review leaves out another task's commits (LOOP-156)
- [ ] 1.3 The other brief scenarios still pass (LOOP-132, LOOP-133, LOOP-134, LOOP-135, LOOP-136, LOOP-153, LOOP-154)

## 2. Prompts
Files: skills/sj-apply/**, crates/sj-adapters/**
- [ ] 2.1 The implementer prompt asks for `fix(<ID>)` on review fixes (SKILL-052)
- [ ] 2.2 The re-review prompt reads `git show <commits>` (SKILL-053)

## 3. Docs
Files: docs/**, site/**, CHANGELOG.md
- [ ] 3.1 Manual and CHANGELOG describe the filter (no-scenario: docs)
