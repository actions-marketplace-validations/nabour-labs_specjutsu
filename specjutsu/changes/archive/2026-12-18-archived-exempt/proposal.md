## Why

`sj gate` reads an `Exempt: <kind> — <why>` line from the `proposal.md` of every change folder the
branch touched, but it skips `changes/archive/` on purpose. `sj spec archive` moves a change's
folder there, so the moment the change is archived, which is the last commit before the PR, its
exemption stops counting and the gate fails with `unspecified change` for a refactor, docs or
config change that was exempt a commit earlier. Found when archiving `edits-no-ls-tree`: the gate
passed before `sj spec archive` and failed after it, and the only way out was a `Specjutsu-Exempt`
trailer on the archive commit.

Kind: bug

## Current Behaviour

A branch changes `src/lib.rs` and its change folder `changes/slug/proposal.md` says
`Exempt: refactor — pure`: `sj gate` passes with an `exempt  refactor` line. After
`sj spec archive slug` moves the folder to `changes/archive/2026-12-18-slug/`, the same branch
fails with `unspecified change: src/lib.rs`.

## Expected Behaviour

The archived proposal that the branch added still exempts the change, so the gate passes with the
same `exempt  refactor` line after archiving as before.

## Unchanged Behaviour

- An archived proposal that is already on the base branch exempts nothing: only folders the
  branch itself touched count, so an old exemption can't cover a new change.
- The proposal of an open change folder still exempts it.

## Impact

- `crates/sj-core/src/gate.rs` (the proposal lookup that skips `archive`), the gate tests, and
  the README and manual paragraphs on exemptions.
