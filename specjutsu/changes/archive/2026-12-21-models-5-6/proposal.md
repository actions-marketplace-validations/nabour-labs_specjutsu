## Why

The balanced default models name Opus 5.5 and Sonnet 5.5. Opus 5.6 and Sonnet 5.6 have replaced
them, so every project that leaves a stage out of `[models]`, and this repository's own skill
chain, runs on the previous versions.

## What Changes

- The balanced defaults move to the new versions at the same efforts: explore
  `claude-opus-5-6`/`high`, tests `claude-sonnet-5-6`/`high`, review `claude-opus-5-6`/`medium`,
  implement `claude-sonnet-5-6`/`medium`, finish `claude-sonnet-5-6`/`low`. After `sj update`, the
  generated Claude Code agents and stage skills carry them.
- The commented `[models]` and `[orchestrate]` blocks that `sj init` and `sj adopt` write name the
  new versions.
- This repository's `specjutsu.toml`, agents and skills use them.
- The README, the homepage and the manual name them, in the Quality and Budget sets too. Fable 5.2
  and Haiku 5.5 stay.

## Capabilities

### New Capabilities

### Modified Capabilities

- `config`: the balanced set and the commented `[models]` and `[orchestrate]` blocks.
- `adapters`: the default `model:` lines on agents and stage skills.

## Impact

- `crates/sj-adapters/src/stages.rs` (`Stage::recommended`, `ORCHESTRATE_RECOMMENDED`).
- A project without `[models]` sees its unedited `.claude/agents/` and `.claude/skills/` files
  change on the next `sj update`. A project that lists its models keeps them.
- `specjutsu.toml`, `.claude/`, README.md, site/index.html, site/manual.html, CHANGELOG.md.
