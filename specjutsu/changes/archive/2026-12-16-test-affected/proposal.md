## Why

After a task's tests pass, the implementer prompt says to run "the package's tests" to check
nothing else broke. In a Cargo workspace configured as one package that is every test binary of
every crate: in this repository, many minutes per task, which is where subagents started
polling with `sleep`. Most tasks touch one or two crates; the rest of the run proves nothing new.

## What Changes

- `sj test --affected` runs the tests that the work since the merge-base could break: for a Cargo
  suite, the workspace members with a changed file and the members that depend on them
  (`cargo test -p …`), or the whole workspace when a root `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain` file or `.cargo/` file changed; for any other suite, the whole suite when a
  changed file is in its package. Uncommitted and untracked files count. `--base <ref>` sets the
  base. It prints `affected: <names>` first, or `test: nothing affected since <base>` and exits 0
  when nothing is.
- The implementer prompt and `writing-good-tests.md` say to run `sj test --affected` instead of
  the package's tests.

## Capabilities

### New Capabilities

### Modified Capabilities

- run: `sj test --affected`.
- skills: the implementer runs the affected tests.

## Impact

- crates/sj-core/src/run/mod.rs (scope), crates/sj-core/src/git.rs (changed files),
  crates/sj-cli/src/main.rs (flags).
- skills/sj-apply/implementer-prompt.md, writing-good-tests.md and copies.
- site/manual.html, README.md, CHANGELOG.md.
