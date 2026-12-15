# Tasks

## 1. Config
Files: crates/sj-core/src/config.rs, crates/sj-core/src/doctor.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 `test_pattern` field on junit suites: parse, validate, write back (CONF-064, CONF-065, CONF-066)

## 2. Generic reader
Files: crates/sj-core/src/testscan/**, crates/sj-core/src/run/**, crates/sj-core/tests/**, crates/sj-cli/tests/**, fixtures/**
- [x] 2.1 Generic reader with default pattern and any-marker spec comments (TRACE-030, TRACE-031, TRACE-033..038)
- [x] 2.2 Use the suite's `test_pattern` in the generic reader (TRACE-032)
- [x] 2.3 A Go test's JUnit case joins the generic test (RUN-026)
- [x] 2.5 Annotations on the declaration line (TRACE-039)
- [x] 2.6 Only annotation-only lines keep a link (TRACE-040, TRACE-041)

## 2b. Audit for other languages
Files: crates/sj-core/src/audit.rs, crates/sj-core/src/testscan/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 2.4 Count Go, Ruby and Kotlin assertions (AUDIT-005..007, AUDIT-014, AUDIT-027..029, AUDIT-038..040)
- [ ] 2.7 Follow same-file helpers in generic test files (AUDIT-041..045)

## 3. Adopt and doctor
Files: crates/sj-core/src/adopt.rs, crates/sj-core/src/doctor.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**, fixtures/**
- [x] 3.1 Adopt writes placeholder junit suites for go.mod, Gemfile, pom.xml and Gradle packages (CONF-067, CONF-068)
- [x] 3.2 Doctor flags placeholder junit suites (CONF-011, CONF-069)
- [ ] 3.3 Adopt notes that Java tests need a test_pattern (CONF-070)

## 4. Docs
Files: README.md, site/manual.html, CHANGELOG.md, docs/**
- [x] 4.1 Document the generic reader, `test_pattern` with examples, adopt's new packages, the doctor line, and audit's assertion counting for other languages (with `assert_helpers` for testify `require.*`); CHANGELOG entry (no-scenario: docs)
- [x] 4.2 Document same-file helpers in other languages, adopt's Java note, nested functions ending a test body, the last test running to the end of the file, and Go `panic` not counting (no-scenario: docs)
