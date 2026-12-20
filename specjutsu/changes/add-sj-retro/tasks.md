# Tasks

## 1. The sj-retro skill
Files: skills/sj-retro/**, crates/sj-adapters/assets/skills/sj-retro/**, .claude/skills/sj-retro/**, .agents/skills/sj-retro/**, crates/sj-adapters/src/claude.rs, crates/sj-adapters/src/skills.rs, crates/sj-adapters/src/stages.rs, crates/sj-adapters/tests/**, crates/sj-cli/tests/**
- [x] 1.1 Ship `sj-retro` in both `SKILLS` arrays; the shared copy gets it (SKILL-001, ADAPT-115..118, ADAPT-125)
- [x] 1.2 The `review` stage's model on the Claude Code copy (ADAPT-126)
- [ ] 1.3 Move the retro rules from `retro.md` into `sj-retro/SKILL.md` (SKILL-086..089)
- [ ] 1.4 Usage and PR comments as inputs (SKILL-110)
- [ ] 1.5 When it runs, and what it records outside a batch (SKILL-111, SKILL-112)
- [ ] 1.6 The batch record as input and output, without naming the orchestrator (SKILL-114)

## 2. The callers
Files: skills/sj-orchestrate/**, crates/sj-adapters/assets/skills/sj-orchestrate/**, .claude/skills/sj-orchestrate/**, skills/sj-finish/**, crates/sj-adapters/assets/skills/sj-finish/**, .claude/skills/sj-finish/**, .agents/skills/sj-finish/**, crates/sj-adapters/src/claude.rs, crates/sj-adapters/tests/**, crates/sj-cli/tests/**
- [ ] 2.1 `sj-orchestrate` runs `sj-retro`; drop `retro.md` from `CLAUDE_REFERENCES`, and the swapped line names no bare `retro.md`; `sj update` removes the installed copy (SKILL-085)
- [ ] 2.2 `sj-finish` offers `sj-retro` before removing the worktree (SKILL-113)

## 3. Docs
Files: README.md, site/index.html, site/manual.html, docs/skill-evals.md, CHANGELOG.md
- [ ] 3.1 README: `sj-retro` in the skills table, "ten" to "eleven" at lines 84, 297, 353, 2579, 2687, 3010, 3095 and 3176, the retro paragraph at 2759 points at `sj-retro`, and the `[models]` review comment and paragraph (about 2873, 2885) name `sj-retro` with `sj-review` (no-scenario: docs)
- [ ] 3.2 site/index.html and site/manual.html: the skill list and the retro step (no-scenario: docs)
- [ ] 3.3 docs/skill-evals.md: an `sj-retro` section; move O4 there and add a pressure test where the user says "just apply them all" (no-scenario: docs)
- [ ] 3.4 CHANGELOG under Unreleased, noting `retro.md` moved into `sj-retro`; the entry at line 66 stays as history (no-scenario: docs)
