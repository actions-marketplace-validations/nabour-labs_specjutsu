## Why

A one-scenario fix goes through the same steps as a large change: brainstorming, a design
document, a per-task review and then a final review. For a change with one task the final
review reads the same diff the task review just approved, and design.md for a wrong error
message has nothing to decide.

On larger changes the final review is useful, but `sj-review` has no mode for it: it is told
in one sentence of `sj-apply` to look for what crosses tasks, and otherwise runs as a full
review of code that was already reviewed task by task.

## What Changes

- `sj next` leaves `final` out of its `review:` line when per-task review is on and the change
  has exactly one task, which names a scenario. A fix made after that task's review, such as
  one for `green-on-base`, gets a fresh review.
- `sj spec new --small` scaffolds a change without design.md and writes a `Size: small` line
  in proposal.md. `sj instructions` doesn't ask for a design while that line is there.
- `sj-review` gets a `## Final mode`: shared names, docs against behaviour, and spec deltas
  against each other and against `specs/`. `sj-apply` runs it for the final review.
- `sj-explore`, `sj-propose` and `sj-clarify` get a small path. A change is small when it is
  one scenario and one task, adds no flag, config key or public API, and deviates from no
  principle. Once any of that stops being true it takes the full path.
- The CLAUDE.md and AGENTS.md blocks name the small path.

Unchanged: the gate, red-before-green, per-task review, and every change that isn't small or
one task.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: the `review:` line, and which artifact `sj instructions` picks.
- `authoring`: `sj spec new --small`.
- `skills`: final mode, the small path, and the agent blocks.

## Impact

- `crates/sj-core/src/agent_loop/{next,instructions}.rs`, `crates/sj-core/src/authoring/mod.rs`,
  `crates/sj-cli/src/main.rs`.
- Skills: `sj-apply`, `sj-review`, `sj-explore`, `sj-propose`, `sj-clarify`, and the blocks in
  `adapters/`, with their synced and installed copies.
- README, CHANGELOG, and any `site/` page that describes these commands.
- One new flag, `--small`. No new config keys, no new dependencies.
