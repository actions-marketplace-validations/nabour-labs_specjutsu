# Tasks

## 1. The [orchestrate] table
Files: crates/sj-core/src/config.rs, crates/sj-core/src/adopt.rs, crates/sj-core/tests/**, crates/sj-cli/tests/it/**
- [x] 1.1 Defaults and validation (CONF-075..080)

## 2. sj-orchestrate keeps to it
Files: skills/sj-orchestrate/**, crates/sj-adapters/assets/skills/sj-orchestrate/**, crates/sj-adapters/src/claude.rs, crates/sj-adapters/tests/skills.rs, crates/sj-adapters/tests/orchestrate.rs, .claude/skills/sj-orchestrate/**
- [x] 2.1 Usage only when on, read at start with sj doctor (SKILL-115, SKILL-116)
- [x] 2.2 Usage steps and the token budget in usage.md (SKILL-116, SKILL-117)
- [ ] 2.3 The archived usage requirements follow `usage = true` (SKILL-077, SKILL-078)

## 3. Docs
Files: README.md, site/manual.html, docs/**, CHANGELOG.md
- [x] 3.1 README and site/manual.html: the `[orchestrate]` table, usage off by default (no-scenario: docs)
- [x] 3.2 CHANGELOG `[Unreleased]` (no-scenario: docs)
