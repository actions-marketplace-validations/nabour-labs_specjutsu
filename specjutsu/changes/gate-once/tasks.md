## 1. sj verify and sj task done
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 1.1 Verify reports awaiting-gate mid-change, for that reason and change only, in text and --json (LOOP-137..141, LOOP-006, LOOP-007, LOOP-080, LOOP-082, LOOP-085, LOOP-087, LOOP-088)
- [x] 1.2 Strict task done checks the box while awaiting the gate (LOOP-142, LOOP-004, LOOP-005, LOOP-086)
- [x] 1.3 Guided task done prints awaiting-gate instead of a warning (LOOP-143)

## 2. Skills
Files: skills/**, crates/sj-adapters/assets/skills/**, crates/sj-adapters/tests/skills.rs, .claude/skills/**, .agents/skills/**
- [x] 2.1 sj-apply gates once before the final review (SKILL-041)
- [x] 2.2 sj-verify and the reviewer prompts read awaiting-gate as expected (SKILL-042)

## 3. Docs
Files: README.md, CHANGELOG.md
- [ ] 3.1 README and CHANGELOG (no-scenario: docs)
