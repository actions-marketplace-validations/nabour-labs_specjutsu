# Tasks

## 1. Shared clash detection
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**
- [ ] 1.1 Move the clash checks and the next-free count where the gate and the rebase both use them; distinct numbers for several clashes (IDS-033, IDS-034)

## 2. sj ids rebase
Files: crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [ ] 2.1 Renumber the delta heading and print the result (IDS-029, IDS-032)
- [ ] 2.2 Rewrite task lines, splitting ranges (IDS-030)
- [ ] 2.3 Rewrite linked tests' spec comments and names, branch side only (IDS-031)
- [ ] 2.4 Dry run (IDS-035)
- [ ] 2.5 Refusals: unknown base, clash outside an open change (IDS-036, IDS-037)

## 3. Ledger
Files: crates/sj-core/src/ledger.rs, crates/sj-core/src/ids/**, crates/sj-cli/tests/**
- [ ] 3.1 `renumbered` record and the reader's mapping (LEDGER-025, LEDGER-026)

## 4. sj-finish
Files: crates/sj-adapters/assets/skills/sj-finish/**, crates/sj-adapters/assets/agents/sj-finish.md, crates/sj-adapters/tests/**, skills/**, .claude/**
- [ ] 4.1 Skill: fetch, rebase, commit, merge, then verify and archive (SKILL-064, SKILL-065)
- [ ] 4.2 Subagent: rebase on id-taken or duplicate-id (SKILL-066)

## 5. Docs
Files: site/**, README.md, CHANGELOG.md, docs/**
- [ ] 5.1 `sj ids rebase` in the manual and README, sj-finish flow, CHANGELOG (no-scenario: docs)
