# Tasks

## 1. Reading transcripts
Files: crates/sj-core/src/usage.rs, crates/sj-core/src/lib.rs, crates/sj-core/tests/usage*.rs, crates/sj-core/tests/fixtures/usage/**
- [ ] 1.1 Find transcripts and subagents, filter by branch, dedupe by message id (LOOP-160, LOOP-161)
- [ ] 1.2 Several branches, session, since and skipped lines (LOOP-162, LOOP-163)

## 2. Prices and output
Files: crates/sj-core/src/usage.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/usage*.rs
- [ ] 2.1 Price file, `$?` and partial total (LOOP-164, LOOP-165)
- [ ] 2.2 `sj usage` subcommand and `--json` (LOOP-166)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 3.1 README: command list entry and an `sj usage` section with the price file format (no-scenario: docs)
- [ ] 3.2 site/manual.html: `sj usage` next to `sj gain` (no-scenario: docs)
- [ ] 3.3 CHANGELOG entry under Unreleased (no-scenario: docs)
