## Why

An agent in a new specjutsu project learns the workflow from the generated instructions
block. The block lists the skills but not the order they run in, so the agent has to piece
the chain together from each skill's description and from `sj next`. And `sj init` and
`sj adopt` write no `[models]` table, so a new project never sees that each stage can run on
its own model: every stage inherits the session's model until someone reads the docs.

## What Changes

- The CLAUDE.md block gains a `Lifecycle:` line giving the skill chain in order
  (sj-explore → sj-propose → sj-clarify → sj-apply (tests → implement → review) → sj-review
  → sj-finish) and a line for the side skills (sj-verify before "done", sj-debug for bugs,
  sj-principles, sj-onboard). These replace the unordered `Skills:` list, keeping the block
  under 1,200 bytes.
- The AGENTS.md block gains a `Lifecycle:` line giving the same chain as stage words
  (explore → propose → clarify → tests → implement → review → verify → finish), since that
  block must not name skills.
- `sj init` and `sj adopt` (including `--dry-run`) write the recommended "balanced" `[models]`
  set into `specjutsu.toml` **commented out**: nothing changes until the user uncomments it.
- README.md and site/manual.html drop the "Two limits for now" paragraph and describe the
  new behaviour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `adapters`: the instructions blocks state the chain's order.
- `config`: init and adopt write the commented recommended `[models]` set.

## Impact

- `crates/sj-adapters/assets/claude/CLAUDE.block.md`, `crates/sj-adapters/assets/agents-md/AGENTS.block.md`
- `crates/sj-adapters/src/stages.rs` (the recommended set), `crates/sj-core/src/config.rs` (`to_toml`)
- Existing projects get the new block text on their next `sj update`; their `specjutsu.toml`
  is not touched.
- README.md, site/manual.html (on top of PR #142, docs/skill-chain).
