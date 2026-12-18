# Tasks

## 1. Tools line in the generated agents
Files: crates/sj-adapters/src/claude.rs, crates/sj-cli/tests/it/stage_models.rs
- [ ] 1.1 Each agent's `tools:` line, reviewer without edit tools (ADAPT-107, ADAPT-108)
- [ ] 1.2 Line placement and no `Agent`, `Task` or MCP tools (ADAPT-109)
- [ ] 1.3 Existing scenarios still hold with the new line (ADAPT-080..082, ADAPT-106)
- [ ] 1.4 `sj update` adds the line to old agents and keeps edited ones (ADAPT-110)

## 2. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [ ] 2.1 README: the subagents and Models per stage sections give each agent's tools, say `sj-review` has no edit tools but keeps Bash, and how to change a list by hand (no-scenario: docs)
- [ ] 2.2 site/manual.html: the five-subagents item and the `[models]` section say the same (no-scenario: docs)
- [ ] 2.3 CHANGELOG `[Unreleased]` → Changed: the `tools:` line, MCP tools no longer inherited, how to add them back (no-scenario: docs)
