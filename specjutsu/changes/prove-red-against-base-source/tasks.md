# Tasks

## 1. Red runs against base source
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/git.rs, crates/sj-cli/tests/**
- [ ] 1.1 Compare a red record's tree with the merge-base on the branch's changed source files (LOOP-081, LOOP-084)
- [ ] 1.2 Report added scenarios red only after the source changed, or whose red tree is gone (LOOP-080, LOOP-085)
- [ ] 1.3 Keep the gate's red-on-base records counting (LOOP-083)
- [ ] 1.4 Strict task done uses the same rule (LOOP-086)
- [ ] 1.5 Verify's unspecified-change check and its fix line (LOOP-082)

## 2. Docs
Files: docs/**, crates/sj-adapters/assets/skills/**, skills/**, CHANGELOG.md
- [ ] 2.1 Explain the new unproven reason and fix in the docs, sj-verify skill and changelog (no-scenario: docs)
