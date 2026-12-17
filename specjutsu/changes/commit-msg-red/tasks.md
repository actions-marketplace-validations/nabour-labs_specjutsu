## 1. The check
Files: crates/sj-core/src/hook.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/git_hook.rs
- [x] 1.1 `sj hook git commit-msg` judges a commit by its named scenarios (ADAPT-089, ADAPT-090, ADAPT-091, ADAPT-095, ADAPT-096, ADAPT-099, ADAPT-100)
- [x] 1.2 Scope and subject parsing: ranges, lists, non-ID scopes, unknown IDs, autosquash (ADAPT-092..094, ADAPT-098)

## 2. Installing it
Files: crates/sj-adapters/src/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/git_hook.rs
- [x] 2.1 Install, remove and print notices for `commit-msg` (ADAPT-065..068, ADAPT-075..077, ADAPT-079, ADAPT-097)
- [x] 2.2 Move an installed pre-commit block on init and update (ADAPT-101, ADAPT-102)
- [x] 2.3 Refuse an unsafe move: non-executable, symlinked or non-text commit-msg (ADAPT-103..105)

## 3. Docs
Files: README.md, CHANGELOG.md, docs/**, site/**
- [x] 3.1 Document the commit-msg check, the migration and what it does not catch (no-scenario: docs)
