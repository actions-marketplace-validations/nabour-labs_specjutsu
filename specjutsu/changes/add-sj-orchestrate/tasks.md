# Tasks

## 1. Install for Claude Code only
Files: crates/sj-adapters/src/claude.rs, crates/sj-adapters/src/global.rs, crates/sj-adapters/src/shared_skills.rs, crates/sj-adapters/assets/claude/CLAUDE.block.md, crates/sj-adapters/tests/**
- [ ] 1.1 `CLAUDE_SKILLS` and `CLAUDE_REFERENCES` in the Claude project install (ADAPT-115)
- [ ] 1.2 Shared skills and other adapters skip them (ADAPT-116)
- [ ] 1.3 Global Claude install (ADAPT-117)
- [ ] 1.4 Kept when hand-edited, removed when unedited (ADAPT-118)
- [ ] 1.5 `Also:` line in the CLAUDE.md block only (ADAPT-119)

## 2. Skill check
Files: crates/sj-adapters/src/skills.rs, crates/sj-adapters/tests/skills.rs
- [ ] 2.1 Check Claude-only skills, require `disable-model-invocation: true` (SKILL-070)

## 3. The skill
Files: skills/sj-orchestrate/**, crates/sj-adapters/assets/skills/sj-orchestrate/**, crates/sj-adapters/tests/skills.rs
- [ ] 3.1 `feature-brief.md`: the chain, the worktree, clarify questions to the user (SKILL-071)
- [ ] 3.2 Starting sessions and the card fallback (SKILL-072)
- [ ] 3.3 Dependencies, parallel limit, overlap hold (SKILL-073)
- [ ] 3.4 The yes from start words, quoted in the brief; asking without it (SKILL-074, SKILL-075)
- [ ] 3.5 Merging one at a time, no `--delete-branch`, `gh pr checks` on wake (SKILL-076)
- [ ] 3.6 Usage before archive, then cleanup (SKILL-077)
- [ ] 3.7 Batch record and a fresh session per batch (SKILL-078)

## 4. Docs
Files: README.md, site/manual.html, site/index.html, docs/skill-evals.md, CHANGELOG.md
- [ ] 4.1 README: the skill chain section (running several features), the skills table and the Claude-only note (no-scenario: docs)
- [ ] 4.2 site/manual.html: skill chain section and the Claude Code adapter list (no-scenario: docs)
- [ ] 4.3 site/index.html: the skills list (no-scenario: docs)
- [ ] 4.4 docs/skill-evals.md: pressure tests for sj-orchestrate ("just merge them all", a refused start, two features on the same file) (no-scenario: docs)
- [ ] 4.5 CHANGELOG entry under Unreleased (no-scenario: docs)
