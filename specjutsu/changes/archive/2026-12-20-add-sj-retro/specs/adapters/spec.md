## ADDED Requirements

### Requirement: Every skills adapter installs sj-retro
Every adapter that installs the `sj-*` skills SHALL install `sj-retro/SKILL.md` with them: in
`.claude/skills/` for Claude Code and in the shared `.agents/skills/` copy, in the project and in
the home folder, with the same `sj update` rules as the other `sj-*` skills.

#### Scenario: ADAPT-125 sj-retro is installed for Claude Code and the shared copy
- **WHEN** `sj init --agents claude,codex` runs in an empty repository
- **THEN** `.claude/skills/sj-retro/SKILL.md` and `.agents/skills/sj-retro/SKILL.md` exist, and each matches the embedded `sj-retro/SKILL.md` apart from the generated marker and Claude Code's model lines

### Requirement: sj-retro carries a stage's model
The Claude Code copy of `sj-retro` SHALL carry the `model:` and `effort:` lines of the `review`
stage in `[models]`, as `sj-review` does. The copy under `.agents/skills/` SHALL have neither.

#### Scenario: ADAPT-126 The retro skill takes its stage's model
- **WHEN** `specjutsu.toml` has `[models]` with `review = { model = "opus", effort = "high" }`, and `sj init --agents claude,codex` runs
- **THEN** `.claude/skills/sj-retro/SKILL.md` has the lines `model: opus` and `effort: high`, and `.agents/skills/sj-retro/SKILL.md` has neither

## MODIFIED Requirements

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
- **THEN** `.agents/skills/` holds the eleven `sj-*` skills, `sj-retro` among them, and no `sj-orchestrate`, and no file outside `.claude/` and the `CLAUDE.md` block (ADAPT-119) names `sj-orchestrate`

#### Scenario: ADAPT-117 The global Claude install has it too
- **WHEN** the user installs the Claude Code adapter in the home folder
- **THEN** `~/.claude/skills/sj-orchestrate/SKILL.md` exists and `~/.agents/skills/` has no `sj-orchestrate`

#### Scenario: ADAPT-118 A hand-edited sj-orchestrate is kept, an unedited one removed
- **WHEN** `.claude/skills/sj-orchestrate/SKILL.md` was edited by hand and the user runs `sj update`, and later removes the Claude Code adapter
- **THEN** `sj update` keeps the edited file and names it as kept, `sj update --force` replaces it, and removing the adapter keeps the edited file and removes the unedited `feature-brief.md`

