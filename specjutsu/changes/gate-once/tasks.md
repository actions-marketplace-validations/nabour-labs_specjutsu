## 1. sj verify and sj task done
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [ ] 1.1 Verify reports awaiting-gate mid-change and a problem once all tasks are checked (LOOP-137, LOOP-138, LOOP-006, LOOP-007, LOOP-080, LOOP-082, LOOP-085, LOOP-087, LOOP-088)
- [ ] 1.2 Only that reason, and only for a qualifying change (LOOP-139, LOOP-140)
- [ ] 1.3 `awaiting_gate` in `sj verify --json` (LOOP-141)
- [ ] 1.4 Strict task done checks the box while awaiting the gate (LOOP-142, LOOP-004, LOOP-005, LOOP-086)

## 2. Skills
Files: crates/sj-adapters/assets/skills/**, crates/sj-adapters/tests/skills.rs, .claude/skills/**, .agents/skills/**
- [ ] 2.1 sj-apply gates once before the final review (SKILL-041)
- [ ] 2.2 sj-verify and the reviewer prompts read awaiting-gate as expected (SKILL-042)

## 3. Docs
Files: README.md, CHANGELOG.md
- [ ] 3.1 README and CHANGELOG (no-scenario: docs)
