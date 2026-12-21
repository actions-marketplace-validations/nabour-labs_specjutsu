## Why

A stage left out of `[models]` runs on the session's model today. A project that never edits
`specjutsu.toml` runs every stage on whatever model the session uses, often the most expensive
one, even though `sj init` and `sj adopt` already write the recommended balanced set. They write
it commented out, and most projects never uncomment it. The balanced set should be what a project
gets when it says nothing.

## What Changes

- **BREAKING** A stage left out of `[models]`, or every stage when there is no `[models]` table,
  runs on its balanced model and effort: explore `claude-opus-5-5`/`high`, tests
  `claude-sonnet-5-5`/`high`, review `claude-opus-5-5`/`medium`, implement
  `claude-sonnet-5-5`/`medium`, finish `claude-sonnet-5-5`/`low`. After `sj update`, the
  generated Claude Code agents and stage skills carry those `model:` and `effort:` lines.
- A listed stage uses only what it lists, as now: `implement = { model = "sonnet" }` gets no
  effort line, and `explore = {}` runs on the session's model.
- `model = "inherit"` on a stage runs it on the session's model: its agent gets
  `model: inherit` and its skills get no `model:` line.
- The commented `[models]` block that `sj init` and `sj adopt` write now shows the defaults in
  effect instead of a suggestion.
- The README, the homepage and the manual say the balanced set is the default. The homepage
  snippet lists `review` before `implement`, the order `sj init` writes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `config`: `[models]` gives a left-out stage its balanced model and effort; init and adopt's
  commented block shows the defaults.
- `adapters`: agents and stage skills carry the balanced lines when `[models]` sets nothing,
  and `model = "inherit"` writes no skill model line.

## Impact

- `crates/sj-adapters/src/stages.rs` (`Stages::model`, `StageModel::lines`),
  `crates/sj-core/src/config.rs` (the comment above the init block).
- A project without `[models]` sees its `.claude/agents/` and `.claude/skills/` files change
  on the next `sj update`. Unedited files are rewritten; hand-edited ones are kept as usual.
- Docs: README.md, site/index.html, site/manual.html, CHANGELOG.md (Unreleased).
