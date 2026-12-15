## Why

The sj skills cover every stage of a change: exploring and proposing, writing tests, review,
implementing and finishing. They all run on the session's model. Planning, test design and
review gain from a stronger model; implementation and the mechanical steps (running tests,
opening the PR, fixing CI) run fine on a cheaper one. Today the only way to split them is to
hand-write agents and wrapper skills outside `.claude/skills/sj-*`, because `sj update`
regenerates those files, and the wrappers drift from the generated skills.

The per-task reviewer is the strongest guarantee in `sj-apply` and, on long changes, the
biggest token cost. Projects want to choose between a review per task and one at the end,
without being able to switch review off.

## What Changes

- `specjutsu.toml` gets a `[models]` table: one entry per stage (`explore`, `tests`, `review`,
  `implement`, `finish`), each with an optional `model` and `effort`. A stage left out
  inherits the session's model, so current behaviour is unchanged.
- `specjutsu.toml` gets a `[review]` table: `plan` (default false), `per_task` (default true),
  `final` (default true) and `max_rounds` (default 3). `per_task = false` with `final = false`
  is a config error, so some review always runs.
- The Claude Code adapter writes four subagents, `.claude/agents/sj-tests.md`,
  `sj-implement.md`, `sj-review.md` and `sj-finish.md`, with the stage's `model` (or
  `inherit`) and `effort`. It adds `model:` and `effort:` to the frontmatter of the Claude
  Code skills of a configured stage. The shared `.agents/skills/` copy, read by tools with no
  per-skill model, gets neither.
- `sj next` prints a `review:` line (and a `review` object in `--json`) with the project's
  review settings, so the `sj-apply` controller follows them.
- `sj-apply` splits its implementer in two: a test-writer that writes the failing tests,
  records red and commits `test(<ID>): red`, and an implementer that makes them green and never
  edits tests. It dispatches the stage subagents by name, runs an optional plan review before
  tests, and follows the `review:` line for per-task and final review.
- `sj-review` gains a plan mode that checks scenarios, coverage and task order before any code.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config`: the `[models]` and `[review]` tables.
- `adapters`: the stage subagents and the stage model in skill frontmatter.
- `loop`: the `review:` line in `sj next`.
- `skills`: the test-writer split, stage dispatch, review settings and plan review.

## Impact

- `crates/sj-adapters` (new `stages` module, Claude adapter, skills and prompts),
  `crates/sj-core` (config, `sj next`, migrate), `crates/sj-cli` (update and init).
- Docs: README, `site/manual.html`, CHANGELOG, the CLAUDE.md and AGENTS.md blocks.
- The CI gate, the ledger and `sj audit` are unchanged.
