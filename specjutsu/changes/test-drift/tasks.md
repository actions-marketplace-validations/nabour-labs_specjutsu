## 1. Detect
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 1.1 Find a scenario's last test commit and whether its test or support files changed since (GATE-130, GATE-131)

## 2. Replay
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 2.1 Run the committed tests on head's code and fail a weakened test (GATE-124, GATE-125, GATE-126, GATE-127)
- [ ] 2.2 Fail tests that no longer compile or load (GATE-128)
- [ ] 2.3 Restore support files with the tests (GATE-129)

## 3. Report
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 3.1 Warn on a test edited by a test commit after its code (GATE-132, GATE-133)

## 4. Docs
Files: README.md, CHANGELOG.md, site/manual.html
- [ ] 4.1 README, CHANGELOG and manual (no-scenario: docs)
