## Context

Follow-ups from the final review of `sj ids rebase` (design in
`changes/archive/2026-12-19-ids-rebase/design.md`).

## Goals / Non-Goals

**Goals:** refuse a revert in progress; name `git am`; test the cherry-pick refusal; stop a
same-named test in another Rust module from carrying records over; untangle `ids` from `gate`;
one spelling of the default branch in sj-finish.

**Non-Goals:** sharing one marker list between `sj-core` and the pre-commit hook in `sj-cli`
(they read the git dir differently and the hook must never fail); module paths for `benches/` or
`examples/`.

## Decisions

- **`git am` is told apart by `rebase-apply/applying`.** git writes that file only for `git am`;
  `git rebase --apply` uses the same folder without it. Rejected: calling both "a rebase or
  `git am`", which is vaguer than git's own state.
- **The revert skip goes in the pre-commit hook too.** A revert reverses commits whose red runs
  are already recorded, like a cherry-pick replays them; judging it would block plain reverts.
- **Module path from the file, prefix match.** The record's prefix must equal the file's module
  path or start with it plus `::`, so `mult::tests::<name>` still matches. The path is read after
  the first `src` or `tests` component, so workspace crates (`crates/x/src/...`) work. Rejected:
  asking cargo for the module tree (slow, needs a build) and dropping the module match (loses
  every cargo record).
- **No module path means the old match.** A crate root or an unknown layout keeps today's rule
  (any module-path prefix), so no record that carries today stops carrying.
- **Helpers move to `spec`.** `under_root` and `base_spec_root` are about the spec root, not the
  gate; `spec` has no dependency on `gate` or `ids`.
- **`origin/<default>` wins.** It is used five times in sj-finish against three for
  `origin/<default branch>`, and in SKILL-065/066/069/070; SKILL-090..092 change to match.

## Risks / Trade-offs

- [A crate root file still matches any module] → inline modules in `lib.rs` would otherwise lose
  their records; same-titled scenarios are rare.
- [A non-standard layout (`#[path]`) derives the wrong module] → the record keeps the old ID and
  shows as unproven, the safe side.
