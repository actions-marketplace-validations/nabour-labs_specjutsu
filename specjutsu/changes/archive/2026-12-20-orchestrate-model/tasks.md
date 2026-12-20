# Tasks

## 1. The [orchestrate] keys
Files: crates/sj-core/src/config.rs, crates/sj-core/src/adopt.rs, crates/sj-adapters/src/stages.rs, crates/sj-core/tests/**, crates/sj-cli/tests/it/**
- [x] 1.1 model, effort, feature_model and feature_effort are read and checked (CONF-075..083)
- [x] 1.2 init and adopt write the commented `[orchestrate]` block (CONF-071..073, CONF-084..086)

## 2. sj-orchestrate applies them
Files: skills/sj-orchestrate/**, crates/sj-adapters/assets/skills/sj-orchestrate/**, crates/sj-adapters/src/claude.rs, crates/sj-adapters/tests/skills.rs, crates/sj-adapters/tests/orchestrate.rs, .claude/skills/sj-orchestrate/**
- [x] 2.1 model.md and the start step: the orchestrator's own session (SKILL-118..120)
- [x] 2.2 Feature sessions start on go and get their model (SKILL-121, SKILL-122, SKILL-126..128)

## 3. Docs
Files: README.md, site/manual.html, docs/**, CHANGELOG.md, specjutsu.toml
- [x] 3.1 README and site/manual.html: the four keys, the switch, the wait for go, the commented block (no-scenario: docs)
- [x] 3.2 CHANGELOG `[Unreleased]` (no-scenario: docs)
- [x] 3.3 This repository's specjutsu.toml gets the commented block (no-scenario: config)
