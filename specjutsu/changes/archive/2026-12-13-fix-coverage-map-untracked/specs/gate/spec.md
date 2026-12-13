## MODIFIED Requirements

### Requirement: Project and agent configuration is not source
The gate's built-in rule SHALL treat `specjutsu.toml` at the repository root, every file under
the root `.specjutsu/ledger/` folder that specjutsu writes its run records to, the coverage map
`.specjutsu/coverage-map.json`, and every file under a root `.claude/`,
`.agents/`, `.agent/`, `.codex/`, `.cursor/`, `.gemini/`, `.kiro/`, `.windsurf/` or `.clinerules/` folder, as non-source, the same as `.github/`.

#### Scenario: GATE-048 [keep] Agent and project config changes need no scenario
- **WHEN** a change edits only `specjutsu.toml`, `.claude/settings.json`, `.agents/hooks.json` and `.cursor/hooks.json`
- **THEN** the gate passes with `gate: pass — no changed scenarios to prove`

#### Scenario: GATE-049 [keep] A nested config-named folder is still source
- **WHEN** a change edits `src/.claude/tool.rs` with no scenario or exemption
- **THEN** the gate fails with `unspecified change: src/.claude/tool.rs`

#### Scenario: GATE-095 [keep] specjutsu's own ledger is not an unspecified change
- **WHEN** a repository whose `.gitignore` doesn't cover `.specjutsu/` is on a branch that only adds `notes.md`, and `sj verify` runs twice
- **THEN** both runs print `verify: ok`, and `sj gate --base main` then passes, though `.specjutsu/ledger/gain.jsonl` is an untracked file

#### Scenario: GATE-096 [keep] A nested ledger-named folder is still source
- **WHEN** a change adds `src/.specjutsu/ledger/cache.rs` with no scenario or exemption
- **THEN** the gate fails with `unspecified change: src/.specjutsu/ledger/cache.rs`

#### Scenario: GATE-097 The coverage map is not an unspecified change
- **WHEN** `.gitignore` covers only `.specjutsu/ledger/`, the root package has `sources = ["**"]`, `.specjutsu/coverage-map.json` exists, and a branch only adds `notes.md`
- **THEN** `sj verify` prints `verify: ok` and `sj gate --base main` passes

#### Scenario: GATE-098 [keep] Other files under .specjutsu are still source
- **WHEN** a change adds `.specjutsu/run.sh` and `src/coverage-map.json` with no scenario or exemption
- **THEN** the gate fails with `unspecified change: .specjutsu/run.sh, src/coverage-map.json`
