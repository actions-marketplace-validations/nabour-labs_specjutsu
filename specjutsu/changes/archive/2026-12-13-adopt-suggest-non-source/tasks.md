# Tasks

## 1. Detection
Files: crates/sj-core/src/adopt.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Tool table and SST detection writing non_source (CONF-051)
- [x] 1.2 Terraform detection (CONF-052)
- [x] 1.3 CDK detection, keeping the app as source, with its note (CONF-053)
- [x] 1.4 Docker detection (CONF-054)
- [x] 1.5 Fixed tool order, dedupe, no key when nothing is detected (CONF-055)
- [x] 1.6 Skip ignored, vendored and tool-output folders during detection (CONF-057)

## 2. Notes
Files: crates/sj-core/src/adopt.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 2.1 One stderr note per detected tool in write and dry-run mode (CONF-056)

## 3. Docs
Files: README.md, CHANGELOG.md
- [x] 3.1 README `sj adopt` section: detected tools, their globs, the notes and the CDK rule (no-scenario: docs)
- [x] 3.2 README `non_source` paragraph: mention that adopt fills it; CHANGELOG entry (no-scenario: docs)
