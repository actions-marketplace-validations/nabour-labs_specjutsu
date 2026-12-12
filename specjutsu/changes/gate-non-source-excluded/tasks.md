## 1. Gate
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/ci.rs, crates/sj-cli/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 1.1 non_source in the unspecified-change hint (GATE-090, GATE-091, GATE-092)
- [ ] 1.2 Keep non_source globs apart in Classifier and report excluded files (GATE-093, GATE-094)
- [ ] 1.3 PR comment lists excluded files (CI-019)

## 2. sj verify
Files: crates/sj-cli/src/**, crates/sj-core/src/**, crates/sj-cli/tests/**
- [ ] 2.1 Verify lists excluded files (LOOP-091)

## 3. Skill
Files: skills/sj-verify/**, crates/sj-adapters/assets/skills/sj-verify/**, crates/sj-adapters/tests/**, .agents/skills/sj-verify/**, .claude/skills/sj-verify/**
- [x] 3.1 sj-verify skill names non_source (SKILL-033)

## 4. Docs
Files: README.md, site/manual.html, CHANGELOG.md, docs/**
- [ ] 4.1 Document non_source with the source rules, the hint and the excluded line; CHANGELOG entry (no-scenario: docs)
