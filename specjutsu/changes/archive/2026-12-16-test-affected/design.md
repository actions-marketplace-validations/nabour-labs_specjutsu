## Context

`sj test` runs everything, one package or suite, or one scenario's tests. Checking that a task
broke nothing else means running a whole package, which in a one-package Cargo workspace is the
whole workspace.

## Goals / Non-Goals

**Goals:** a check scoped to what changed, cheap enough to run after every task.

**Non-Goals:** test-level impact analysis; dependency graphs for non-Cargo runners; replacing
`sj verify` or CI's full run.

## Decisions

- **Crates, from `cargo metadata --no-deps`.** Path dependencies between workspace members give
  the reverse-dependency closure with no network. Finer (per test binary) selection would need
  the module graph; crate level is safe and already cuts most of the run.
- **Root build files mean the whole workspace.** A lock file, root manifest, toolchain or
  `.cargo/` config change can affect any crate.
- **Other runners: package granularity.** Without a dependency graph the safe unit is the
  package's suite.
- **Changed files include uncommitted and untracked ones**, since the check runs before commit.
- **Nothing affected is success**, with no ledger record: there is no run to record.

## Risks / Trade-offs

- [A crate reads a file outside its folder at build or test time (e.g. `include_str!("../../x")`)]
  → its tests won't run for that file's change. CI's full run catches it; the docs say so.
- [Several packages share files] → each package containing the file runs.
