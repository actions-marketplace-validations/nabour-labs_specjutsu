# Tasks

## 1. Rebase refusals
Files: crates/sj-core/src/ids/rebase.rs, crates/sj-cli/tests/it/ids_rebase.rs
- [x] 1.1 Cherry-pick refusal test (IDS-058)
- [x] 1.2 Refuse a revert, name a git am (IDS-059, IDS-060, IDS-036, IDS-037, IDS-044, IDS-046)

## 2. Pre-commit hook
Files: crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/git_hook.rs
- [x] 2.1 Skip a revert in progress (ADAPT-120, ADAPT-069..073, ADAPT-078)
- [x] 2.2 The commit-msg hook names the revert skip (ADAPT-089..100)

## 3. Ledger module match
Files: crates/sj-core/src/ledger.rs, crates/sj-cli/tests/it/ledger_renumber.rs
- [x] 3.1 Derive the module path from the file (LEDGER-031)
- [x] 3.2 Tie the module match to the moved file (LEDGER-029, LEDGER-030, LEDGER-025..028)

## 4. Skill wording
Files: crates/sj-adapters/assets/**, skills/**, crates/sj-adapters/tests/skills.rs, .claude/**
- [x] 4.1 sj-finish says origin/<default> (SKILL-090..092)

## 5. Cleanup and docs
Files: crates/sj-core/src/**, README.md, site/**, CHANGELOG.md
- [x] 5.1 Move base_spec_root and under_root into spec (no-scenario: refactor)
- [x] 5.2 README, manual and CHANGELOG (no-scenario: docs)
