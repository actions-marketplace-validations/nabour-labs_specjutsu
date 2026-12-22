# Tasks

## 1. Setting
Files: crates/sj-core/src/config.rs, crates/sj-core/src/adopt.rs, crates/sj-core/tests/config*.rs, crates/sj-cli/tests/it/**
- [x] 1.1 Read `[gate] unarchived` and refuse other values and keys (CONF-090, CONF-091)

## 2. Gate and verify
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/ci.rs, crates/sj-core/src/agent_loop/verify.rs, crates/sj-core/src/authoring/**, crates/sj-cli/src/main.rs, crates/sj-core/tests/**, crates/sj-cli/tests/it/**
- [x] 2.1 The gate reports a change the branch finished but did not archive, and still records its proof when that is its only failure (GATE-194..197, LOOP-230)
- [x] 2.2 `sj verify` warns about finished open changes, in text and `--json` (LOOP-226..229)

## 3. Skill
Files: skills/sj-apply/**, crates/sj-adapters/assets/skills/sj-apply/**, .claude/skills/sj-apply/**, .agents/skills/sj-apply/**, skills/sj-finish/**, crates/sj-adapters/assets/skills/sj-finish/**, .claude/skills/sj-finish/**, .agents/skills/sj-finish/**, crates/sj-adapters/tests/unarchived.rs
- [x] 3.1 The gate step of `sj-apply` says the `unarchived` failure is expected (SKILL-142)
- [ ] 3.2 The archive step of `sj-finish` names `[gate] unarchived` for teams that archive after the merge (SKILL-145)

## 4. Docs
Files: README.md, site/manual.html, CHANGELOG.md, CONTRIBUTING.md
- [x] 4.1 Describe the gate failure, the verify warning and `[gate] unarchived` in README.md and site/manual.html, and add the CHANGELOG entry with the upgrade note (no-scenario: docs)
