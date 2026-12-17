## 1. The review line
Files: crates/sj-core/src/agent_loop/**, crates/sj-adapters/src/stages.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 1.1 Leave `final` out for a one-task change (LOOP-144, LOOP-106, LOOP-107)

## 2. Small scaffold
Files: crates/sj-core/src/authoring/**, crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 2.1 `sj spec new --small`, alone and with `--bug` (SPEC-103, SPEC-104, SPEC-001, SPEC-002)
- [x] 2.2 `sj instructions` skips design for a small change (LOOP-145, LOOP-012..019)
- [ ] 2.3 A fresh `--small` scaffold counts as an unwritten proposal (LOOP-146)

## 3. Skills
Files: skills/**, adapters/**, crates/sj-adapters/assets/**, crates/sj-adapters/tests/**, .claude/**, .agents/**, CLAUDE.md, AGENTS.md
- [x] 3.1 Final mode in sj-review, and sj-apply with and without `final` (SKILL-043, SKILL-044, SKILL-038, SKILL-011..013)
- [x] 3.2 Small path in sj-explore, sj-propose and sj-clarify (SKILL-045..047)
- [x] 3.3 The CLAUDE.md and AGENTS.md blocks name the small path (SKILL-048)

## 4. Docs
Files: README.md, CHANGELOG.md, docs/**, site/**
- [x] 4.1 README, CHANGELOG and site pages (no-scenario: docs)
