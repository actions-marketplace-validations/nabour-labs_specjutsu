## Why

The skill chain (sj-explore → sj-propose → sj-clarify → sj-apply → sj-review → sj-finish)
drives one change in one session. Running several features means starting a session and a
worktree for each, keeping two of them from editing the same files, waiting for dependencies,
merging green PRs one at a time and cleaning up afterwards, all by hand. Claude Code desktop
can start and message sessions, so one skill can do that bookkeeping while each feature still
runs the normal chain in its own session.

## What Changes

- New skill `sj-orchestrate`, started only by the user (`disable-model-invocation: true`). It
  takes several features, starts one Claude Code session per feature in its own worktree on
  `spec/<feature>`, and has each run the full chain from the brief in `feature-brief.md`.
- It runs features in parallel up to a limit (default 3), never two whose files overlap
  (checked with `sj status --worktrees`), and starts a feature only once its dependencies are
  merged.
- The user's words when starting a batch are the yes for the outward actions they name, for
  that batch, in that session. Feature sessions get those words quoted in their brief for the
  push and PR. The orchestrator does the merges itself, one at a time. Without those words it
  asks before each merge.
- Feature sessions send tagged messages (`STATUS`, `QUESTION`, `BLOCKED`, `PR`, `READY`,
  `DONE`). Questions go through the orchestrator, which answers from the specs or asks the user.
- It merges a PR only when checks are green and the final `sj-review` approved its head commit.
- Before archiving a feature's session it records `sj usage` for the session and every branch
  the feature used, then archives the session and removes the worktree and branches.
- On start it resumes from the batch record and the linked sessions. It never writes feature
  code, pushes to the default branch or releases.
- It keeps a batch record at `.specjutsu/orchestrate/<batch>.md` and tells the user to start a
  fresh orchestrator session for each batch.
- `sj update` installs it for Claude Code only (`.claude/skills/`, project and global), never in
  `.agents/skills/` or for other tools. The Claude Code `CLAUDE.md` block names it.

## Capabilities

### New Capabilities

### Modified Capabilities

- `skills`: the new skill's content and its check.
- `adapters`: Claude-only skills, and the `CLAUDE.md` block's `Also:` line.

## Impact

- New `skills/sj-orchestrate/SKILL.md` and `feature-brief.md`, copied to
  `crates/sj-adapters/assets/skills/sj-orchestrate/`.
- `crates/sj-adapters/src/claude.rs`: a Claude-only skill list next to `SKILLS` and its
  references, used by `skills_plan_with`, `skills_remove` and `has_skills` for Claude's copy
  only. **Overlap:** branch `claude/agent-tool-limits-9ee6a1` (change
  `subagent-tool-limits`) edits the agent frontmatter code in the same file (`AGENTS`,
  `agent_source`). Different functions; rebase whichever lands second.
- `crates/sj-adapters/src/skills.rs`: the skill check also reads Claude-only skills.
- `crates/sj-adapters/assets/claude/CLAUDE.block.md`: the `Also:` line.
- Depends on `sj usage` (being built in the `sj-usage` session, branch
  `claude/sj-usage-39c985`) and on `status-across-worktrees` (`sj status --worktrees`); land
  those first. `add-orchestrate-retro` builds on this one.
- Relies on change `finish-asks-before-outward` (PR #185): feature sessions run `sj-finish`,
  which asks before push, PR and merge unless the brief names the user's yes.
- Docs: README (skill chain, skills table), `site/manual.html`, `site/index.html`,
  `docs/skill-evals.md`, CHANGELOG.
