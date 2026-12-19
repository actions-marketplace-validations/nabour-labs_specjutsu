# Tasks

## 1. sj ids rebase
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**, crates/sj-core/src/testscan/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 1.1 Clash checks shared with the gate; renumber the delta heading and print the result (IDS-029, IDS-032, IDS-034, IDS-038, IDS-039)
- [x] 1.2 Distinct next-free numbers for several clashes (IDS-033)
- [x] 1.3 Rewrite task lines, splitting ranges, and print an indented line per changed file (IDS-030)
- [x] 1.4 Rewrite linked tests' spec comments and names, branch side only (IDS-031, IDS-040, IDS-041, IDS-042)
- [x] 1.5 Dry run (IDS-035)
- [x] 1.6 Refusals: unknown base, clash outside an open change (IDS-036, IDS-037)
- [x] 1.7 The gate's fix line names sj ids rebase and distinct IDs (GATE-099..103, GATE-186)
- [x] 1.8 A new scenario under a MODIFIED requirement is the branch's own (IDS-043)
- [x] 1.9 Refuse while a merge is in progress (IDS-044)
- [x] 1.10 A duplicate with a base open change renumbers the branch's copy (IDS-045)
- [x] 1.11 Refuse while a rebase is in progress (IDS-046)

## 2. Ledger
Files: crates/sj-core/src/ledger.rs, crates/sj-core/src/ids/**, crates/sj-cli/tests/**
- [x] 2.1 `renumbered` record and the reader's mapping (LEDGER-025, LEDGER-026)
- [x] 2.2 Match moved tests by file and name (LEDGER-027)
- [x] 2.3 Match cargo records by module path (LEDGER-028)

## 3. sj-finish
Files: crates/sj-adapters/assets/skills/sj-finish/**, crates/sj-adapters/assets/claude/agents/sj-finish.md, crates/sj-adapters/tests/**, skills/**, .claude/**, .agents/**, adapters/**
- [x] 3.1 Skill: fetch, rebase, commit, merge, then verify and archive (SKILL-092, SKILL-090)
- [x] 3.2 Subagent: rebase on id-taken or duplicate-id (SKILL-091)

## 4. Agent blocks
Files: crates/sj-adapters/assets/claude/**, crates/sj-adapters/assets/agents-md/**, crates/sj-adapters/tests/**, CLAUDE.md, AGENTS.md, .agents/**, .claude/**, adapters/**
- [x] 4.1 CLAUDE.md and AGENTS.md blocks name sj ids rebase (SKILL-093)

## 5. Docs
Files: site/**, README.md, CHANGELOG.md, docs/**
- [x] 5.1 `sj ids rebase` in the manual and README, sj-finish flow, CHANGELOG (no-scenario: docs)
