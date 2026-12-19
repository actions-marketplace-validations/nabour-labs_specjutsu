# Tasks

## 1. Worktree board
Files: crates/sj-core/src/git.rs, crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 1.1 List worktrees and read each one's changes and ledger (LOOP-180)
- [x] 1.2 Missing worktree folder is reported (LOOP-181)
- [x] 1.3 `--worktrees --json` (LOOP-182)

## 2. Overlap check
Files: crates/sj-core/src/agent_loop/**, crates/sj-cli/src/main.rs, crates/sj-core/tests/**, crates/sj-cli/tests/**
- [x] 2.1 Prefix overlap between Files globs of different worktrees (LOOP-183)
- [ ] 2.2 Change without a Files line is named (LOOP-184)
- [ ] 2.3 Repeated globs, the same change in two worktrees, and the JSON overlaps (LOOP-185, LOOP-186)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 3.1 README `sj status` section: `--worktrees`, the overlap lines and the prefix rule (no-scenario: docs)
- [ ] 3.2 site/manual.html: the flag in the parallel-work and worktree paragraphs (no-scenario: docs)
- [ ] 3.3 CHANGELOG entry under Unreleased (no-scenario: docs)
