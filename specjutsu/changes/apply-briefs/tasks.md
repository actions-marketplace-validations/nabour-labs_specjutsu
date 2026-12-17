# Tasks

## 1. sj next

Files: crates/sj-core/src/agent_loop/next.rs, crates/sj-core/src/agent_loop/brief.rs, crates/sj-core/src/agent_loop/mod.rs, crates/sj-adapters/src/claude.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/next_brief.rs

- [x] 1.1 `sj next --task <N>` (LOOP-131)
- [x] 1.2 `sj next --brief` with the prompts filled in, `--since` and the project's prompt (LOOP-132, LOOP-133, LOOP-134, LOOP-135)
- [ ] 1.3 A brief leaves out the changed-files list and the `review:` line (LOOP-136)

## 2. Prompts, agents and skills

Files: skills/sj-apply/*, adapters/claude/agents/*, crates/sj-adapters/assets/**, .claude/**, .agents/**, crates/sj-adapters/tests/*.rs, crates/sj-cli/tests/*.rs

- [x] 2.1 The agents work from the brief and never sleep-poll (ADAPT-088)
- [ ] 2.2 `sj-apply` dispatches with briefs; the prompts drop the fields `sj` fills (SKILL-038)
- [ ] 2.3 `writing-good-tests.md` at most 6,000 bytes (SKILL-039)

## 3. Docs

- [ ] 3.1 Manual, README and changelog for `--task`, `--brief` and `--since` (no-scenario: docs)
