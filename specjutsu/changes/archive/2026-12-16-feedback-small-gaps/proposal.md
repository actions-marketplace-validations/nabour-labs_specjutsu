# Proposal: feedback-small-gaps

## Why

Two adopters reported small gaps. In a vitest monorepo `sj test` said 108 passed while
`pnpm test` said 114, with nothing explaining why. The cause is that `sj test` folds every
case of an `it.each` (or pytest `parametrize`) test into the one traced test it belongs
to, so 114 runner cases count as 108 tests. The summary never says so.

`sj spec new` prints the next ID for every prefix already in use, but a change that adds a
new capability has no way to see the prefix that capability will get. Users guessed it.

The Antigravity adapter's differences from Claude Code's are undocumented, and the
generated `CLAUDE.md`/`AGENTS.md` block's last line ("edit outside it") does not say that
text outside the block survives `sj update`.

## What Changes

- `sj test`'s summary adds `(<n> runner cases: each .each/parametrize test counts once)`
  when the runner reported more cases than the summary counts; `--json` adds `cases`.
- `sj spec new <change> --capability <name>` (repeatable) prints `next <PREFIX>-001` for a
  capability with no scenarios yet, using `[ids.prefixes]` or the derived prefix, and
  refuses a capability whose prefix another capability already uses.
- Docs: how the Antigravity hook differs from Claude's; the generated block's last line
  and the `sj update` docs say text above and below the block is kept.

## Capabilities

- run (modified: summary counts)
- authoring (modified: `sj spec new --capability`)

## Impact

`crates/sj-core/src/run/` (case counting), `crates/sj-cli/src/main.rs` (summary,
`spec new` flag), the block templates in `crates/sj-adapters/assets/` and `adapters/`,
README.md, site/manual.html, CHANGELOG.md. No breaking change: `--json` gains a field.
