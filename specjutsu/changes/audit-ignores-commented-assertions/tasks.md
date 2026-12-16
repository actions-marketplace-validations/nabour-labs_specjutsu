# Tasks

## 1. Counting
Files: crates/sj-core/src/audit.rs, crates/sj-core/src/testscan/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Blank Rust and JS/TS comments before counting assertions (AUDIT-046, AUDIT-047)
- [x] 1.2 Blank Python comments; strings never start one (AUDIT-048, AUDIT-049)
- [ ] 1.3 Same-file helper calls and helper bodies read the blanked text (AUDIT-050)
- [ ] 1.4 Commented-out `#[should_panic]` and rewritten expectations (AUDIT-051, AUDIT-052)

## 2. Docs
Files: README.md, CHANGELOG.md, site/manual.html
- [ ] 2.1 CHANGELOG entry, and say where the audit is described that comments don't count (no-scenario: docs)
