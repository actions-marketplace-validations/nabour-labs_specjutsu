# Tasks

## 1. Find helpers
Files: crates/sj-core/src/testscan/**, crates/sj-core/src/audit.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 List function definitions with their extents per language and count Rust same-file helper calls (AUDIT-030)
- [x] 1.2 Follow helpers transitively; fix line names assert_helpers (AUDIT-031)
- [x] 1.3 [P] Python and JS/TS helpers (AUDIT-032)
- [x] 1.4 Existing assertion counting unchanged (AUDIT-005, AUDIT-006, AUDIT-007, AUDIT-014, AUDIT-027)

## 2. Weakening
Files: crates/sj-core/src/audit.rs, crates/sj-core/src/testscan/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 2.1 Dropping helper calls weakens the test (AUDIT-033)
- [x] 2.2 Report a helper whose own count dropped as weakened-test once; callers count against base ∪ head helpers (AUDIT-034)
- [x] 2.3 A call counts on a side only where that side still defines the helper (AUDIT-035)
- [x] 2.4 Compare a moved or renamed test's count with the base test it matches (AUDIT-036)
- [x] 2.5 `Type::name(` counts only for types implemented in the file (AUDIT-037)
- [x] 2.6 Comment lines and a test's own declaration are not calls; generic TS helpers are followed (AUDIT-032, AUDIT-033)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md, docs/**
- [x] 3.1 Document same-file helper following and when to use assert_helpers; CHANGELOG entry (no-scenario: docs)
