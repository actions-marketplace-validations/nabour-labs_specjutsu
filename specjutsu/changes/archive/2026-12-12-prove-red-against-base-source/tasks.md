# Tasks

## 1. Red runs against base source
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/git.rs, crates/sj-cli/tests/**
- [x] 1.1 Count an sj test red record only when the branch's changed source files matched the merge-base at its tree (LOOP-080)
- [x] 1.2 A red record whose tree is gone does not count (LOOP-085)
- [x] 1.5 Every red run still counts on the default branch itself (LOOP-088)
- [x] 1.3 Strict task done uses the same rule (LOOP-086)
- [x] 1.4 Verify's unspecified-change check and its fix line (LOOP-082, LOOP-087)

## 2. Docs
Files: docs/**, crates/sj-adapters/assets/skills/**, skills/**, CHANGELOG.md
- [x] 2.1 Explain the new unproven reason and fix in the docs, sj-verify skill and changelog (no-scenario: docs)
