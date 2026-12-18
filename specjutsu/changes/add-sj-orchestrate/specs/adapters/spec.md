## ADDED Requirements

### Requirement: Claude-only skills are installed for Claude Code alone
The Claude Code adapter SHALL install the Claude-only skill `sj-orchestrate` and its reference
`feature-brief.md` into `.claude/skills/` wherever it installs the `sj-*` skills, in the project
and in the home folder, with the same rules: `sj update` brings an unedited copy up to date and
keeps a hand-edited one unless `--force`, and removing the adapter removes an unedited copy and
keeps a hand-edited one. No other adapter, and not the shared `.agents/skills/` folder, SHALL
receive it.

#### Scenario: ADAPT-115 The Claude adapter installs sj-orchestrate
- **WHEN** a project with the Claude Code adapter runs `sj update`
- **THEN** `.claude/skills/sj-orchestrate/SKILL.md` and `.claude/skills/sj-orchestrate/feature-brief.md` exist and match the embedded copies byte for byte

#### Scenario: ADAPT-116 Shared skills and other tools never get sj-orchestrate
- **WHEN** a project installs the Codex, Gemini CLI, Antigravity, Cursor, Copilot, Windsurf and Kiro adapters alongside Claude Code and runs `sj update`
- **THEN** `.agents/skills/` holds the ten `sj-*` skills and no `sj-orchestrate`, and no file outside `.claude/` names `sj-orchestrate`

#### Scenario: ADAPT-117 The global Claude install has it too
- **WHEN** the user installs the Claude Code adapter in the home folder
- **THEN** `~/.claude/skills/sj-orchestrate/SKILL.md` exists and `~/.agents/skills/` has no `sj-orchestrate`

#### Scenario: ADAPT-118 A hand-edited sj-orchestrate is kept, an unedited one removed
- **WHEN** `.claude/skills/sj-orchestrate/SKILL.md` was edited by hand and the user runs `sj update`, and later removes the Claude Code adapter
- **THEN** `sj update` keeps the edited file and names it as kept, `sj update --force` replaces it, and removing the adapter keeps the edited file and removes the unedited `feature-brief.md`

### Requirement: The CLAUDE.md block names sj-orchestrate
The Claude Code `CLAUDE.md` block's `Also:` line SHALL name `sj-orchestrate` for running several
features at once. The `AGENTS.md` block SHALL NOT name it.

#### Scenario: ADAPT-119 Only the CLAUDE.md block names sj-orchestrate
- **WHEN** `sj update` writes the `CLAUDE.md` block and the `AGENTS.md` block
- **THEN** the `CLAUDE.md` block's `Also:` line names `sj-orchestrate` and the `AGENTS.md` block does not
