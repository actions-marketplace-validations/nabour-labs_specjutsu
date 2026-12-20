## Context

`status::overlaps` compares the `Files:` globs of open changes in different worktrees by prefix.
`sj-orchestrate` holds a feature that an `overlap` line names until the other one merges. Any
`overlap` line therefore costs parallel work, so a line must mean a real risk.

This revises the first proposal, written before the orchestrator had run on real changes.

## Goals / Non-Goals

- Goals: name collisions that the `Files:` lines miss; stop holding features over files that merge
  easily; check a feature before it has a change.
- Non-Goals: predicting conflicts line by line; deciding what to do about an overlap; scenario ID
  clashes, which `sj ids reserve` and `sj ids rebase` handle.

## Decisions

- **The same requirement, not the same capability.** The first proposal made any two changes to
  one capability overlap. In this repository nearly every change touches `skills` or `loop`, so
  features would seldom run in parallel. Two changes that add requirements to one capability meet
  in a text conflict that is settled by keeping both. Two that modify the same requirement undo
  each other, so only that is an overlap. Names are compared exactly, as archive does.
- **Only unlisted changed files.** A changed file that its own change's `Files:` covers is already
  compared through the glob. Printing it again would double every line.
- **A branch's files belong to the changes it edits.** An open change on the default branch shows
  in every worktree. So a worktree's changed files count for a change only when that worktree also
  changed the change's own folder, open or archived.
- **Archived changes count until merged.** They are found by the branch's changed
  `changes/archive/<date>-<name>/` folder. Nothing compares their `Files:` any more, so all their
  changed files count. Once merged, the branch has no difference from the base and they drop out.
- **The spec folder is left out of changed files.** Archiving edits `specs/<capability>/spec.md`,
  which would bring back the capability overlap by another route.
- **One line per pair of changes and glob,** with the first path and a count. An archived change
  with thirty files against `crates/**` would otherwise print thirty lines. The JSON has them all.
- **`shared` is a project setting with no default.** Whether `README.md` merges easily depends on
  the project. Rejected: a built-in `CHANGELOG.md`, which would change today's output unasked.
  Rejected: the name `append_only`, since `README.md` is edited in many places.
- **Shared pairs are still printed.** A setting that hid them would be hard to notice when wrong.
- **`--planned` prints only its own result,** including a line that says there is no overlap. The
  orchestrator asks one question before each start and shouldn't pay for every worktree's status.
- **No `--planned-capability`.** A capability isn't an overlap any more, and the requirements a
  planned feature will modify aren't known yet.

## Risks / Trade-offs

- A branch merged by squash still differs from the base, so it counts until its worktree is
  removed. The orchestrator removes it right after the merge.
- One `git diff` and one `git ls-files` per worktree are added, only with `--worktrees`.
- Two changes to one capability still meet in a text conflict when the second merges. It is small,
  and `sj-finish` merges the default branch before archiving.
- A running feature that has no change yet is invisible to sj. The orchestrator still compares
  expected files itself for those.
