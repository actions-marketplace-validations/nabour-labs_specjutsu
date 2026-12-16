## Context

`gate::prepare` gathers everything `sj gate` and `sj verify` check, against the merge-base
of `--base` and HEAD. It reads the merge-base's spec files from git and head's from the
working tree. A clash comes from work on the base branch *after* the fork, which the
merge-base doesn't have, so the base tip has to be read too.

## Goals / Non-Goals

**Goals:**
- Catch an ID that a branch adds and the base tip already uses for another scenario, before
  merge, in CI and locally.
- Catch a duplicate inside the head tree, the state after merging base into the branch.
- Name the next free ID in the fix.

**Non-Goals:**
- Reserving IDs at `sj spec new` time: it can't see other unpushed branches either.
- Renumbering automatically.

## Decisions

- **Added by the branch = at head, not at the merge-base.** An ID the branch only modifies
  or keeps already exists at the merge-base, so it can't clash. Rejected: comparing all head
  IDs with the base tip, which flags every MODIFIED scenario.
- **Compare with the base tip, not only the merge-base.** In a GitHub PR the gate runs on the
  merge ref, so the merge-base is the tip anyway; locally `sj verify` uses `origin/main`,
  which is as fresh as the last fetch. Rejected: fetching in verify (network in a local check).
- **Same text is not a clash.** A scenario's fingerprint text (name and steps) equal on both
  sides is the same scenario arriving by two paths (stacked branches, cherry-picks). Once
  such a branch merges the base, its own change still ADDs an ID that `specs/` now has; that
  is a `duplicate-id`, as `sj spec validate` and archive already say, and the fix is to drop
  the change's copy.
- **The head duplicate check reuses `sj spec validate`'s duplicate rule**, so the two can't
  disagree. Only its `duplicate ID` errors count; its other format errors stay with
  `sj spec validate`.
- **Next free ID** is the highest number for the prefix across head and the base tip,
  archives included (IDs are never reused), plus one, zero-padded like the clashing ID.

## Risks / Trade-offs

- [A stale local `origin/main` misses a clash] → CI on the merge ref still catches it.
- [Reading the base tip costs one `git show` per spec file] → only when the tip differs from
  the merge-base.
