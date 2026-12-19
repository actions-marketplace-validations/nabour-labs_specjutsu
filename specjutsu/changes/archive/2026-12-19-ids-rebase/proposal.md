## Why

Two branches cut from the same `main` both take the next free scenario ID, say `MATH-002`,
because a new ID is the highest number in use plus one (IDS-006) and neither branch can see the
other. When the first PR merges, the second fails `sj gate` / `sj verify` with `id-taken` or
`duplicate-id` (GATE-099..103, LOOP-108). The fix line names the next free ID, but the fix
itself is manual: rename the scenario heading in the change's delta spec, every task line
that names it, and every test's spec tag or name, then run the test red again because the
ledger holds the red run under the old ID. Miss one place and verify fails again. With
several agents working in parallel this happens on nearly every second PR.

Spotting the clash is solved; fixing it should be one command, run by sj-finish before it
merges the default branch, so the clash never reaches CI.

## What Changes

- New `sj ids rebase --base <ref>`: finds the branch's scenario IDs that clash with `<ref>`
  by the gate's rules, renumbers the branch's scenario to the next free ID in the open
  change's delta specs, its `tasks.md` and the spec tags and names of the tests linked to it,
  and prints one line per renumber. `--dry-run` lists the renumbers and writes nothing.
- The ledger carries a renumbered test's earlier records over to its new ID, so the
  red-before-green proof survives the renumber.
- The gate's and verify's fix line for an ID clash names `sj ids rebase --base <base>`, and
  several clashes of one prefix get distinct IDs. The CLAUDE.md and AGENTS.md blocks mention
  the command.
- `sj-finish` fetches and runs `sj ids rebase --base origin/<default branch>` before it
  merges the default branch and before `sj verify`, and archives only once the branch is up
  to date. The `sj-finish` subagent runs it when CI reports `id-taken` or `duplicate-id`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ids`: `sj ids rebase`.
- `ledger`: records carried over a renumber.
- `gate`: the clash fix line.
- `skills`: `sj-finish` skill and subagent.

## Impact

- `crates/sj-core/src/ids.rs`, a new module for the rebase, and
  `crates/sj-core/src/gate.rs`: the clash checks move to code both the gate and the rebase use.
- `crates/sj-core/src/ledger.rs`: a new `renumbered` record kind.
- `crates/sj-cli/src/main.rs`: the `rebase` subcommand of `sj ids`.
- `crates/sj-adapters/assets/skills/sj-finish/SKILL.md` and
  `crates/sj-adapters/assets/claude/agents/sj-finish.md`.
- Docs: `site/manual.html`, `README.md`, `CHANGELOG.md`.
- No new dependencies.
