## Context

sj-cli's tests are 107 files under `crates/sj-cli/tests/`, each a separate Cargo test binary.
55 of them declare the shared helpers with
`#[path = "../../sj-core/tests/support/mod.rs"] mod support;`.

## Goals / Non-Goals

- Goal: one test binary for sj-cli, same tests, same names, all green on Linux, macOS and Windows.
- Non-goal: changing any test body, merging helpers that are duplicated between files, or
  renaming tests. Each file keeps its own private helpers inside its own module.

## Decisions

- **Layout `tests/it/main.rs` plus `tests/it/<file>.rs`.** Cargo discovers `tests/it/main.rs` as
  the target `it`; sj 0.7.0 maps a file in `tests/it/` to `--test it`. Rejected: `autotests = false`
  with a `[[test]]` entry, because it adds config that a missing file silently bypasses.
- **`support` declared once in `main.rs`** with the `#[path]` attribute, and modules write
  `use crate::support::...`. Rejected: keeping 55 `#[path]` copies, which would compile the
  helpers 55 times and need a different relative path from inside `it/`.
- **File name is the module name**, so `sj test` and the gate join on `file module + test name`.
- **One mechanical task.** Moving files with `git mv` keeps history. A scripted move is checked
  by the test count (809 before, 809 after) and by `cargo test -p specjutsu`.

## Risks / Trade-offs

- A helper name clash cannot happen because every file's items are private to its module.
- Tests that share process state (environment variables, current directory) now run in one
  process. The suite already runs each test in its own temp dir, but a test that calls
  `set_var` or `set_current_dir` would race with others. The task greps for both and fails the
  move if any are found.
- Linux has more executable-permission tests; running them in one process can show
  `Text file busy` flakes. Checked by running the binary on the CI Linux job.
- The bare-name join of `sj test <ID>` can misattribute a same-named test in another module.
  The names carry scenario IDs and there are no duplicate test names today.
