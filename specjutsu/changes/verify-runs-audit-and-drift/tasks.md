# Tasks

## 1. Audit in verify
Files: crates/sj-core/src/agent_loop/verify.rs, crates/sj-core/src/gate.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [ ] 1.1 Verify reports audit failures with the gate's line and fix (LOOP-100)
- [ ] 1.2 Whole-branch scope and allow trailer printed under the fix (LOOP-101)
- [ ] 1.3 Allowed findings are not problems (LOOP-102)
- [ ] 1.4 No registry lookups from verify (LOOP-103)
- [ ] 1.5 Audit warnings are verify warnings (LOOP-105)

## 2. Drift in verify
Files: crates/sj-core/src/agent_loop/verify.rs, crates/sj-cli/tests/**
- [ ] 2.1 Drift failures are problems, drift warnings are warnings (LOOP-104)

## 3. Docs
Files: crates/sj-adapters/assets/skills/**, skills/**, .claude/skills/**, .agents/skills/**, docs/**, CHANGELOG.md
- [ ] 3.1 sj-verify skill table lists audit and drift lines; CHANGELOG entry; regenerate adapters with `sj update` (no-scenario: docs)
