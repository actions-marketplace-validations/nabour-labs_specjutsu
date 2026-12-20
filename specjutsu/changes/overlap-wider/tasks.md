# Tasks

## 1. More kinds of overlap
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/authoring/**, crates/sj-core/src/git.rs, crates/sj-core/tests/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**
- [ ] 1.1 The same requirement in two open changes (LOOP-214, LOOP-183..186)
- [ ] 1.2 Unlisted changed files (LOOP-215)
- [ ] 1.3 Changes archived on an unmerged branch (LOOP-216, LOOP-222)
- [ ] 1.4 `--base` and the worktrees that can't be compared (LOOP-217, LOOP-223, LOOP-224)

## 2. Shared files
Files: crates/sj-core/src/config.rs, crates/sj-core/src/adopt.rs, crates/sj-core/src/agent_loop/**, crates/sj-core/tests/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**
- [ ] 2.1 `[overlap] shared` is read and checked (CONF-087)
- [ ] 2.2 Shared pairs are printed apart (LOOP-218, LOOP-225)
- [ ] 2.3 The order of the lines and the JSON (LOOP-219)

## 3. Planned features
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/tests/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/it/**
- [ ] 3.1 `--planned` (LOOP-220, LOOP-221)
- [ ] 3.2 `--planned --json` and the usage error (LOOP-226)

## 4. The orchestrator uses it
Files: skills/sj-orchestrate/**, crates/sj-adapters/assets/skills/sj-orchestrate/**, crates/sj-adapters/tests/skills.rs, .claude/skills/sj-orchestrate/**
- [ ] 4.1 The start check, making room in `SKILL.md` (SKILL-129, SKILL-073)

## 5. Docs
Files: README.md, site/manual.html, docs/skill-evals.md, CHANGELOG.md, specjutsu.toml
- [ ] 5.1 README, site/manual.html and CHANGELOG: the overlap kinds, `[overlap] shared`, `--base` and `--planned` (no-scenario: docs)
- [ ] 5.2 docs/skill-evals.md: an eval where only shared files meet and both features run (no-scenario: docs)
- [ ] 5.3 This repository's specjutsu.toml gets a commented `[overlap]` block (no-scenario: config)
