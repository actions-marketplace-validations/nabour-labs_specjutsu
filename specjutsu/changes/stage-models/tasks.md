# Tasks

## 1. Config
Files: crates/sj-adapters/src/stages.rs, crates/sj-adapters/src/lib.rs, crates/sj-core/src/config.rs, crates/sj-core/tests/config.rs
- [x] 1.1 Parse and validate [models] and [review] (CONF-058..063)

## 2. sj next
Files: crates/sj-core/src/agent_loop/next.rs, crates/sj-cli/tests/next_review.rs
- [x] 2.1 Print the review settings (LOOP-106..107)

## 3. Claude adapter
Files: crates/sj-adapters/src/**, crates/sj-core/src/migrate/mod.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/stage_models.rs, crates/sj-adapters/tests/superpowers.rs
- [x] 3.1 Write the stage agents and skill frontmatter (ADAPT-080..085)

## 4. Skills
Files: skills/**, crates/sj-adapters/assets/**, crates/sj-adapters/src/claude.rs, crates/sj-adapters/src/skills.rs, crates/sj-adapters/tests/skills.rs, skills/COVERAGE.md
- [x] 4.1 Split the implementer and follow the review settings (SKILL-034..035)
- [x] 4.2 Add plan mode to sj-review (SKILL-036)

## 5. Docs
- [x] 5.1 Document [models], [review], the stage agents and the review line (no-scenario: docs)
