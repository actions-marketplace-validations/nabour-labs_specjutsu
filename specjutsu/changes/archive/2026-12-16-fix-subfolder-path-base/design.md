## Context

`Git` runs every command in the project root. Git answers on two bases there: `diff
--name-only` names files from the repository's top, while `ls-files`, `ls-tree` and pathspecs
are relative to the current folder, and `show <rev>:<path>` reads `<path>` from the top.
`Git::changed_files` mixed the two in one list. PR #126 added `changed_files_under_root`
(`diff --relative`) for the edit-hook notice only, so the gate and audit would not change in
the same PR.

## Goals / Non-Goals

**Goals:** one base, the project root, for every path `Git` returns or takes; gate, audit,
verify and next agree in a subfolder project.

**Non-Goals:** projects that span several folders of a repository; `sj migrate`, which works
from the repository's top on purpose.

## Decisions

- Normalise in `Git`, not in each caller. `changed_files` and `diff_names` pass `--relative`,
  which both strips the prefix and leaves out files outside the root; `show` reads
  `<rev>:./<path>`, which git resolves from the current folder. `ls-tree`, `ls-files` and
  `hunks` pathspecs are already relative to it. `changed_files_under_root` goes: it is now
  `changed_files`. Alternative: a `prefix` passed to every caller to strip by hand; rejected,
  as each new caller would have to remember it.
- Red-on-base checks out the whole repository, then works in `<checkout>/<prefix>`
  (`Git::prefix`, from `rev-parse --show-prefix`).
- Files outside the project are left out of the gate's changed files: they belong to other
  projects in the repository, and the edit-hook notice already left them out.

## Risks / Trade-offs

- [A change outside the project folder that the project's tests depend on goes unseen] ->
  the same holds for spec and test discovery today, which only look under the root.
