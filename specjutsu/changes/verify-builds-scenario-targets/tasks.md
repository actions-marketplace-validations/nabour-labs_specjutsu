# Tasks

## 1. Scenario runs build their own targets
Files: crates/sj-core/src/run/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Narrow a one-package, integration-test-only scenario run (RUN-027, RUN-028, RUN-031)
- [x] 1.2 Fall back to the whole workspace when autotests is off (no-scenario: same behaviour as base, a guard for 1.1's narrowing; see design)
- [x] 1.3 verify builds every target once, names broken test files (LOOP-108..110)

## 2. Docs
Files: README.md, site/manual.html
- [x] 2.1 Say which targets sj test <ID> and sj verify build (no-scenario: docs)
