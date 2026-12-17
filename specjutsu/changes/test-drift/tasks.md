## 1. Replay
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Run the last test commit's tests and support files on head's code when they changed, and fail a weakened test (GATE-150, GATE-151, GATE-152, GATE-153, GATE-155, GATE-156, GATE-157, GATE-160, GATE-161)
- [x] 1.2 Fail tests that no longer compile or load (GATE-154)

## 2. Report
Files: crates/sj-core/src/**, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 2.1 Warn on a test edited by a test commit after its code (GATE-158, GATE-159)

- [ ] 2.2 Keep the check honest across test commits, merges and shared files (GATE-162, GATE-163, GATE-164)

- [ ] 2.3 Compare the whole file, and name every commit that edited the test (GATE-166, GATE-167, GATE-168)

## 3. Docs
Files: README.md, CHANGELOG.md, site/manual.html
- [x] 3.1 README, CHANGELOG and manual (no-scenario: docs)
