# Tasks

## 1. Default models
Files: crates/sj-adapters/src/stages.rs, crates/sj-core/tests/config.rs, crates/sj-cli/tests/it/init_models.rs, crates/sj-cli/tests/it/init_orchestrate.rs, crates/sj-cli/tests/it/stage_models.rs
- [x] 1.1 The balanced set and the orchestrator's suggested model name Opus 5.6 and Sonnet 5.6 (CONF-058, CONF-071..073, CONF-084, CONF-086, CONF-088, CONF-089, ADAPT-081, ADAPT-127, ADAPT-128)
- [x] 1.2 The scenarios beside them, copied unchanged, still pass (CONF-059..061, CONF-085, ADAPT-080, ADAPT-082..085, ADAPT-106..110, ADAPT-129)

## 2. This repository and docs
Files: specjutsu.toml, .claude/**, README.md, site/index.html, site/manual.html, CHANGELOG.md
- [x] 2.1 `specjutsu.toml` names the new versions, and `sj update` rewrites the agents and skills (no-scenario: config)
- [x] 2.2 README, homepage and manual name the new versions in every block, table and sentence, with the commented blocks matching what the built `sj init` writes; the changelog's Unreleased entries name them and released entries stay (no-scenario: docs)
