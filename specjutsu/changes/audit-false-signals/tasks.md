# Tasks

## 1. Audit false signals
Files: crates/sj-core/src/audit.rs, crates/sj-core/src/testscan/**, crates/sj-cli/tests/**
- [x] 1.1 A pytest.skip( in a comment does not mark a test skipped (AUDIT-003, AUDIT-004, AUDIT-060, AUDIT-061)
- [ ] 1.2 Rust test detection ignores lines inside string literals (AUDIT-062, AUDIT-063)
- [x] 1.3 Moved helpers are compared with their base version by name (AUDIT-033..036, AUDIT-064..066)

## 2. Docs
Files: README.md, CHANGELOG.md, site/**, docs/**
- [x] 2.1 CHANGELOG entry and audit docs for the three fixes (no-scenario: docs)
