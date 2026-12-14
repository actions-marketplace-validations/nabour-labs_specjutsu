# Tasks

## 1. Counting
Files: crates/sj-core/src/audit.rs, crates/sj-core/src/testscan/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 1.1 Blank Rust and JS/TS comments before counting assertions (AUDIT-039, AUDIT-040)
- [ ] 1.2 Blank Python comments; strings never start one (AUDIT-041, AUDIT-042)
- [ ] 1.3 Same-file helper calls read the blanked text (AUDIT-043)
- [ ] 1.4 Commented-out `#[should_panic]` and rewritten expectations (AUDIT-044, AUDIT-045)

## 2. Docs
Files: README.md, CHANGELOG.md, site/manual.html
- [ ] 2.1 CHANGELOG entry, and say where the audit is described that comments don't count (no-scenario: docs)
