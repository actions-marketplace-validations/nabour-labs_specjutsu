# Tasks

## 1. sj ids rebase
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [ ] 1.1 Clash checks shared with the gate; renumber the delta heading and print the result (IDS-029, IDS-032, IDS-034)
- [ ] 1.2 Distinct next-free numbers for several clashes (IDS-033)
- [ ] 1.3 Rewrite task lines, splitting ranges (IDS-030)
- [ ] 1.4 Rewrite linked tests' spec comments and names, branch side only (IDS-031)
- [ ] 1.5 Dry run (IDS-035)
- [ ] 1.6 Refusals: unknown base, clash outside an open change (IDS-036, IDS-037)

## 2. Ledger
Files: crates/sj-core/src/ledger.rs, crates/sj-core/src/ids/**, crates/sj-cli/tests/**
- [ ] 2.1 `renumbered` record and the reader's mapping (LEDGER-025, LEDGER-026)

## 3. sj-finish
Files: crates/sj-adapters/assets/skills/sj-finish/**, crates/sj-adapters/assets/agents/sj-finish.md, crates/sj-adapters/tests/**, skills/**, .claude/**
- [ ] 3.1 Skill: fetch, rebase, commit, merge, then verify and archive (SKILL-064, SKILL-065)
- [ ] 3.2 Subagent: rebase on id-taken or duplicate-id (SKILL-066)

## 4. Docs
Files: site/**, README.md, CHANGELOG.md, docs/**
- [ ] 4.1 `sj ids rebase` in the manual and README, sj-finish flow, CHANGELOG (no-scenario: docs)
