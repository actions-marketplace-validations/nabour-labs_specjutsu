## Why

When `specjutsu.toml` sits in a subfolder of its git repository (`pkg/` in a monorepo), the
git helpers hand back paths on different bases: `git diff --name-only` names files from the
repository's top (`pkg/src/lib.rs`), `git ls-files` and `git ls-tree` from the project root
(`src/lib.rs`), and `git show <rev>:<path>` reads a path from the top. `sj gate` and
`sj verify` then stop with a `git show … failed` error as soon as the base has a spec file,
`sj audit` matches no changed file to a test and misses a weakened one, and `sj next` lists a
mix of both bases. PR #126 fixed the same mismatch locally for `sj verify`'s edit-hook
notice; this change moves that into the shared helpers.

Kind: bug

## Current Behaviour

With the project in `pkg/` and a base that holds `openspec/specs/math/spec.md`:

- `sj gate --base main` and `sj verify` fail with `git show <mb>:openspec/specs/math/spec.md
  failed: fatal: path 'pkg/openspec/specs/math/spec.md' exists, but not
  'openspec/specs/math/spec.md'`.
- `sj audit --base main` prints `audit: clean` after the change removes the only assertion
  of `math_001_one` in `tests/one.rs`.
- `sj next` lists `pkg/src/lib.rs` for a committed change and `src/extra.rs` for an untracked
  file, and lists files outside `pkg/`.

## Expected Behaviour

Every git path specjutsu reads is relative to the project root, and files outside it are
left out. The gate, verify, audit and next judge a project in a subfolder exactly as they
would judge it at the top of its repository.

## Unchanged Behaviour

A project at the top of its repository is judged as before; the existing gate, audit and
loop tests pin that.

## Impact

`crates/sj-core/src/git.rs` (`changed_files`, `diff_names`, `show`, a new `prefix`),
`gate.rs` (the base checkout for red-on-base runs in the project folder), `hook.rs` (uses
the shared helper in place of its own). Docs: CHANGELOG, manual.
