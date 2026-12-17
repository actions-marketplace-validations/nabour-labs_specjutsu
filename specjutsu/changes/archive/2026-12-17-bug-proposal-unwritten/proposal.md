## Why

`sj spec new <name> --bug` writes the bug-fix scaffold as `proposal.md`, but `sj instructions`
counts a proposal as unwritten only when it equals the resolved `proposal.md` template. An
untouched bug scaffold therefore looks written, and the agent is told to write `specs` before
anyone has described the bug.

Kind: bug

## Current Behaviour

`sj spec new d --bug`, no edits, `sj instructions d` prints `artifact specs`.

## Expected Behaviour

The same commands print `artifact proposal`.

## Unchanged Behaviour

A bug proposal with any edit counts as written (LOOP-148).

## Impact

`crates/sj-core/src/agent_loop/instructions.rs`, `crates/sj-core/src/authoring/mod.rs`.
