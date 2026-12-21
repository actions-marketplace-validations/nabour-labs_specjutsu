# Tasks

## 1. Recommended models and the round default
Files: crates/sj-adapters/src/stages.rs, crates/sj-adapters/src/skills.rs, crates/sj-adapters/assets/skills/sj-apply/**, skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**, crates/sj-adapters/tests/**, crates/sj-cli/tests/**, crates/sj-core/tests/**
- [ ] 1.1 `sj init` and `sj adopt` recommend the cost-balanced stage models (CONF-071..073)
- [ ] 1.2 `[review] max_rounds` defaults to 2, in `sj next` and sj-apply (LOOP-106, LOOP-107, LOOP-144, SKILL-011; unchanged: CONF-062, CONF-063, SKILL-012, SKILL-013)

## 2. The orchestrator runs features and fixes together
Files: crates/sj-adapters/assets/skills/sj-orchestrate/**, skills/sj-orchestrate/**, .claude/skills/sj-orchestrate/**, crates/sj-adapters/tests/**
- [ ] 2.1 A batch mixes features and fixes under one schedule (SKILL-134)
- [ ] 2.2 The fix path finds and records the root cause, then fixes test-first (SKILL-135, SKILL-136)

## 3. Docs
Files: README.md, site/manual.html, site/index.html, CHANGELOG.md
- [ ] 3.1 README, manual and front page: new defaults, mixed batches and the fix path (no-scenario: docs)
