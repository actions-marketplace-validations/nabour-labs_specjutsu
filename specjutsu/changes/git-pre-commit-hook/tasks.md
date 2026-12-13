# Tasks

## 1. Install
Files: crates/sj-adapters/src/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 1.1 `sj init --agents git` creates or appends the marked pre-commit block (ADAPT-065, ADAPT-066)
- [x] 1.2 `core.hooksPath` prints the line instead of writing (ADAPT-067)
- [x] 1.3 `auto` leaves `git` out (ADAPT-068)

## 2. Check
Files: crates/sj-cli/src/main.rs, crates/sj-core/src/hook.rs, crates/sj-cli/tests/**
- [x] 2.1 `sj hook git pre-commit` blocks staged source files before red (ADAPT-069, ADAPT-070)
- [x] 2.2 Advisory mode warns and exits 0 (ADAPT-071)
- [x] 2.3 Merges, rebases and cherry-picks are skipped (ADAPT-072)
- [x] 2.4 A broken config or missing `sj` lets the commit through (ADAPT-073)

## 3. Doctor
Files: crates/sj-adapters/src/enforcement.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 3.1 `git: hook` line and the hint when agent hooks lack it (ADAPT-074)

## 4. Docs
Files: site/manual.html, CHANGELOG.md, README.md
- [x] 4.1 Document the git adapter and `--no-verify` in site/manual.html, README and CHANGELOG (no-scenario: docs)

## 5. Review fixes
Files: crates/sj-adapters/src/**, crates/sj-cli/src/main.rs, crates/sj-core/src/hook.rs, crates/sj-cli/tests/**
- [x] 5.1 Init leaves a hook that would not run the block alone (ADAPT-075)
- [x] 5.2 Init keeps an existing hook's mode (ADAPT-076)
- [ ] 5.3 Init skips `git` outside a git repository (ADAPT-077, ADAPT-079)
- [ ] 5.4 The pre-commit check judges each path in its nearest project (ADAPT-078)
- [ ] 5.5 Update the docs for 5.1–5.4, husky-only hooksPath wording, committing before `sj task done`, and the README section order (no-scenario: docs)
