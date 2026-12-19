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
- **THEN** `.agents/skills/` holds the ten `sj-*` skills and no `sj-orchestrate`, and no file outside `.claude/` and the `CLAUDE.md` block (ADAPT-119) names `sj-orchestrate`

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

## MODIFIED Requirements

### Requirement: Skills are shared through .agents/skills
When an installed agent other than Claude Code reads skills from `.agents/skills/`, `sj init` SHALL write the shared `sj-*` skills there with the same content rules as `.claude/skills/`. Claude Code SHALL keep its copy under `.claude/skills/`, which also holds the Claude-only skills; skills SHALL be written as files, not symbolic links. `sj update` SHALL keep both copies in step, keep hand-edited skills unless `--force`, and `sj init --remove-agents` SHALL delete `.agents/skills/sj-*` once no installed agent reads that folder.

#### Scenario: ADAPT-032 [keep] Codex and Gemini share one skills folder
- **WHEN** `sj init --agents claude,codex,gemini` runs
- **THEN** each shared `sj-*` skill exists once under `.agents/skills/` and once under `.claude/skills/`, and the two copies of `sj-apply/SKILL.md` are byte-identical

#### Scenario: ADAPT-033 Removing the last reader removes the shared skills
- **WHEN** `codex` and `gemini` are installed, `sj init --remove-agents codex` runs, then `sj init --remove-agents gemini` runs
- **THEN** `.agents/skills/sj-apply/SKILL.md` still exists after the first removal and is gone after the second, and any non-`sj-` skill in `.agents/skills/` is untouched
