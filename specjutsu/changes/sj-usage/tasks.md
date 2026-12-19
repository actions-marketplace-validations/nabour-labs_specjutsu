# Tasks

## 1. Records and totals

Files: crates/sj-core/src/usage/**, crates/sj-core/src/lib.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/usage_cmd.rs, crates/sj-cli/tests/it/main.rs

- [x] 1.1 Claude Code transcript reader: assistant calls with dedupe by message id, stage from the meta file, skipped-line count; `sj usage --branch` prints the stage table (LOOP-158, LOOP-159, LOOP-171)
- [x] 1.2 Model and task tables, task from the brief or the description (LOOP-160, LOOP-161)
- [x] 1.3 JSON report and the no-text rule (LOOP-172, LOOP-162)

## 2. Selection

Files: crates/sj-core/src/usage/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/usage_cmd.rs

- [x] 2.1 Only this repository's project folders, from `$CLAUDE_CONFIG_DIR` or `~/.claude` (LOOP-170)
- [x] 2.2 Per-message branch, `--session`, `--since`, the current branch by default, nothing selected (LOOP-165, LOOP-166, LOOP-167, LOOP-168, LOOP-169)
- [x] 2.3 Change to branches from the transcripts, and the unknown-change error (LOOP-163, LOOP-164, LOOP-173, LOOP-174)

## 3. Docs

Files: README.md, site/**, docs/**, CHANGELOG.md

- [x] 3.1 README command reference, `site/manual.html`, `docs/` command lists and CHANGELOG describe `sj usage` (no-scenario: docs)
