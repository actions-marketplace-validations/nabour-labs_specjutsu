## Context

`sj spec archive` finds shared edits in `conflicts()` (`authoring/archive.rs`, SPEC-032) using
`edited()`: the MODIFIED, REMOVED and RENAMED-from names of a delta, keyed by capability and the
folded name. It runs only on the changes named in one archive run, so an overlap between two open
changes is not seen until then. `CheckReport` (`authoring/check.rs`) already has a `warnings` list
that never fails the check (SPEC-041).

## Goals / Non-Goals

**Goals:** show an overlap while the change is still being written, naming the other change.

**Non-Goals:** blocking anything, merging deltas automatically, or changing SPEC-032's archive
refusal.

## Decisions

- **Warn in `sj spec check`, not `validate`.** `validate` is a structural pass/fail and its
  failures block archive; an overlap with someone else's open change is advice that may resolve by
  archive order. Rejected: warning from both, since the same line twice is noise.
- **Reuse `edited()`.** Make it `pub(super)` and key on `(capability, fold(name))` as `conflicts()`
  does, so the two checks agree on what counts as the same requirement. Rejected: a second parser.
- **Edits only, not ADDED.** Two changes adding the same name are caught by validate's duplicate
  checks; the hand-merge risk is in edits to existing text.
- **One warning per other change per requirement**, ordered by change name, so output is stable.

## Risks / Trade-offs

- A change abandoned but left open warns every other change that touches its requirements; the
  message names it so the owner can archive or delete it.
- `sj spec check` now reads every open change's deltas; they are small and `conflicts()` already
  does the same for archive.
