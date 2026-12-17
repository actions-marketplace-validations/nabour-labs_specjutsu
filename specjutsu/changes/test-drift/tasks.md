## 1. Replay
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 1.1 Run the last test commit's tests and support files on head's code when they changed, and fail a weakened test (GATE-124, GATE-125, GATE-126, GATE-127, GATE-129, GATE-130, GATE-131, GATE-134, GATE-135)
- [ ] 1.2 Fail tests that no longer compile or load (GATE-128)

## 2. Report
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [ ] 2.1 Warn on a test edited by a test commit after its code (GATE-132, GATE-133)

## 3. Docs
Files: README.md, CHANGELOG.md, site/manual.html
- [ ] 3.1 README, CHANGELOG and manual (no-scenario: docs)
