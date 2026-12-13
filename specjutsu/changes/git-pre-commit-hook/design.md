## Context

`sj_core::hook::decide(root, path)` is the agent-neutral pre-edit decision; `sj hook check-edit`
already exposes it by exit code. Adapters are installed and removed by name through
`sj init --agents/--remove-agents`, and `sj doctor` lists them via `enforcement::levels`. Git runs
`pre-commit` from the common git directory's `hooks/` unless `core.hooksPath` points elsewhere.

## Goals / Non-Goals

**Goals:**
- A local red-first backstop that holds whichever agent tool, folder or editor made the change.
- Opt-in, removable byte for byte, and never in the way of merges or a broken setup.

**Non-Goals:**
- Stopping a determined bypass: `--no-verify` is the documented escape hatch; the CI gate
  (GATE-007) remains the hard line.
- Writing into husky, lefthook or pre-commit framework config.
- Judging staged content: the decision depends on the path and the ledger, not file contents.

## Decisions

- **`git` as an adapter name.** Reuses install, remove, doctor lines and the remove hint with no
  new flag. Rejected: `sj init --git-hook` / `--no-git-hook` flags, a second install and removal
  path to keep in step.
- **Opt-in, never in `auto`.** A commit hook affects humans too; the user chose opt-in. Doctor's
  hint makes it discoverable.
- **Staged paths, including deletions.** The commit is what lands; deleting source before red is
  an implementation change like any other. Rejected: working-tree changes, which would block a
  commit for files it does not contain.
- **Exit 1 with `--no-verify` named.** Git aborts on any non-zero; naming the bypass keeps a human
  unblocked. Rejected: exit 2 as the agent hooks use, which means nothing different to git.
- **Skip merges, rebases and cherry-picks.** Those replay commits already judged elsewhere, and
  the active task rarely matches them.
- **Fail open.** Same rule as ADAPT-009: a broken config or missing `sj` must not stop commits.
- **Print, don't write, under `core.hooksPath`.** Those files belong to another tool that may
  regenerate them.
- **Doctor under `core.hooksPath` shows the hooksPath line, not the init hint.** Git ignores a
  block in `.git/hooks` once `core.hooksPath` is set, so doctor prints no `git: hook` there, and
  `sj init --agents git` cannot write there, so it prints the hint `git: core.hooksPath is
  <path>; add "sj hook git pre-commit" to its pre-commit hook` instead. Outside a git repository
  it prints no git hint at all.
- **Write nothing where the block would not run.** A hook in another language, or one that
  `exec`s or `exit`s at top level (a `pre-commit.sample` copy, the pre-commit framework's own
  hook), gets the line to add printed instead, as under `core.hooksPath`. Rejected: appending
  anyway, which breaks every commit for a Python hook and is dead code after `exec`.
- **Keep an existing hook's mode.** Git skips a non-executable hook; a user may have switched
  theirs off on purpose, so only a file init creates is made executable.
- **Judge each staged path in its nearest project.** A `specjutsu.toml` in a subfolder is a
  project of its own, as `decide` already allows; the hook runs from the work tree's top.
  Rejected: writing `--root` into the block, which the common hooks folder shares across
  worktrees and which can name only one project.
- **Skip `git` outside a repository.** `sj init --agents claude,git` in a plain folder still
  installs `claude`.

## Risks / Trade-offs

- [An agent learns to use `--no-verify`] -> the CI gate still fails a test that passes on base,
  and `edit-hook-silence-notice` reports unchecked edits.
- [An agent commits once at the end, so the block comes late] -> it still stops the commit and
  names the scenarios; the notice change reports earlier.
- [A user's pre-commit exits before our appended block] -> documented; the block is appended so
  the user's script stays first and unchanged.
- [Speed] -> one `decide` per staged file; merge-base classification runs only when a scenario
  lacks a red run, as in the agent hooks.
