## 1. The setting
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-adapters/src/stages.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 1.1 Parse `[apply] pairing` and refuse a bad value or key (CONF-074)
- [x] 1.2 `sj next` prints the resolved `pairing:` line (LOOP-149..152, LOOP-132)

## 2. The single subagent
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**, skills/sj-apply/**, adapters/**, crates/sj-adapters/**, .claude/**, .agents/**
- [x] 2.1 `single-prompt.md` and `sj next --brief single` (LOOP-153, LOOP-154, SKILL-050, LOOP-132..136)
- [x] 2.2 The `sj-single` agent (ADAPT-106, ADAPT-080..082)

## 3. Skills
Files: skills/**, crates/sj-adapters/assets/**, crates/sj-adapters/tests/**, .claude/**, .agents/**
- [x] 3.1 `sj-apply` follows the `pairing:` line and always reviews a single task (SKILL-049, SKILL-035)
- [x] 3.2 The task reviewer flags a green commit that edits the tests (SKILL-051)

## 4. Docs
Files: README.md, CHANGELOG.md, docs/**, site/**
- [x] 4.1 README, CHANGELOG and manual (no-scenario: docs)
