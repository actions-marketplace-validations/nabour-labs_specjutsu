# Tasks

## 1. ID clashes in the gate
Files: crates/sj-core/src/gate.rs, crates/sj-cli/tests/gate_id_clash.rs
- [x] 1.1 Added IDs taken on the base tip, and the next free ID (GATE-099, GATE-100, GATE-102, GATE-103)
- [ ] 1.2 Duplicate IDs at head (GATE-101)

## 2. sj verify
Files: crates/sj-core/src/agent_loop/verify.rs, crates/sj-cli/tests/gate_id_clash.rs
- [ ] 2.1 Report ID clashes with their fix (LOOP-108)

## 3. Docs
Files: docs/**, site/**, README.md, CHANGELOG.md, crates/sj-adapters/assets/skills/**
- [ ] 3.1 Gate and verify docs, CHANGELOG (no-scenario: docs)
