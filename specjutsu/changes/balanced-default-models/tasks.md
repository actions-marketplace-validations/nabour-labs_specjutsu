# Tasks

## 1. Balanced default per stage
Files: crates/sj-adapters/src/stages.rs, crates/sj-adapters/src/claude.rs, crates/sj-core/src/config.rs, crates/sj-core/tests/config.rs, crates/sj-cli/tests/it/init_models.rs, crates/sj-cli/tests/it/stage_models.rs
- [x] 1.1 A stage left out of `[models]` gets its balanced model and effort; a listed stage takes only what it lists (CONF-058, CONF-088, CONF-089, CONF-071)
- [x] 1.2 Agents and stage skills carry the balanced lines; `model = "inherit"` writes no skill model line (ADAPT-081, ADAPT-127, ADAPT-128, ADAPT-129)

## 2. Docs
Files: README.md, site/index.html, site/manual.html, CHANGELOG.md, crates/sj-core/src/config.rs
- [ ] 2.1 README, homepage and manual describe the balanced default and `model = "inherit"`; homepage snippet in init order; changelog entry (no-scenario: docs)
