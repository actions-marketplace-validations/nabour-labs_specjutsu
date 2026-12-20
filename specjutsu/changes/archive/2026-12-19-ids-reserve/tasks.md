# Tasks

## 1. Local folder and reservations
Files: crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**, crates/sj-core/src/git.rs, crates/sj-core/src/local.rs, crates/sj-cli/src/**, crates/sj-cli/tests/it/**
- [x] 1.1 `sj ids reserve` with the lock, in the main worktree's self-ignoring `.specjutsu/` (IDS-049, IDS-050, IDS-051, IDS-057)
- [x] 1.2 Parallel reservations never share a number (IDS-052)
- [x] 1.3 `sj ids release`, and `sj spec archive` releases (IDS-055, IDS-056)

## 2. Next IDs and names across worktrees
Files: crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**, crates/sj-core/src/authoring/**, crates/sj-core/src/agent_loop/instructions.rs, crates/sj-core/src/agent_loop/status.rs, crates/sj-cli/src/**, crates/sj-cli/tests/it/**
- [x] 2.1 Next IDs count other worktrees' open changes (IDS-053)
- [x] 2.2 A change's own reservation is offered first (IDS-054)
- [x] 2.3 `sj spec new` refuses a name open in another worktree (SPEC-105)
- [x] 2.4 `sj spec new` offers a change its own reservation (IDS-047)
- [x] 2.5 A failed release after archiving is a warning (IDS-048)

## 3. The orchestrator uses them
Files: skills/sj-orchestrate/**, crates/sj-adapters/assets/skills/sj-orchestrate/**, crates/sj-adapters/tests/skills.rs, .claude/skills/sj-orchestrate/**
- [x] 3.1 Reserve before start, IDs in the brief, release when done (SKILL-094)

## 4. Docs
Files: README.md, site/manual.html, docs/**, CHANGELOG.md
- [x] 4.1 README and site/manual.html: `sj ids reserve|release`, the `.specjutsu/` folder, next IDs across worktrees (no-scenario: docs)
- [x] 4.2 CHANGELOG `[Unreleased]` → Added (no-scenario: docs)
