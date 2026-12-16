## Context

`sj verify` (`agent_loop/verify.rs`) calls `run::run_tests` with `Scope::Scenario(id)` for each
scenario. `run::resolve` turns that scope into `cargo test --workspace` plus a name filter, and
`cargo_test_detailed` first runs `cargo test --no-run` with the same arguments. So every
scenario run builds every test target in the workspace. `TestFn.file` already gives each
mapped test's file.

## Goals / Non-Goals

**Goals:** scenario runs build only the integration-test targets that hold their tests, with
the same results as today.

**Non-Goals:** narrowing `sj gate` or CI (they must build everything), unscoped or package
`sj test`, non-Cargo runners (they already run files), or narrowing unit tests in `src/`.

## Decisions

- **Narrow only to integration-test targets of one package.** A file at
  `<pkg>/tests/<name>.rs` or `<pkg>/tests/<name>/main.rs` is Cargo's target `<name>` by
  default; the package name comes from the nearest `Cargo.toml`. Anything else falls back to
  `--workspace`. Rejected: also narrowing `--lib` and multi-package selections. Cargo applies
  `--test` to every `-p` given, so a target missing from one package is an error, and unit-test
  targets need their crate type worked out. Both fallbacks cost only speed, never correctness.
- **Custom `[[test]]` targets with a `path` or a different `name`.** Read the package's
  `Cargo.toml` `[[test]]` entries; a file listed there uses its declared name. A file in
  `tests/` that matches no target (for example, a shared `tests/common/mod.rs`) can't hold a
  mapped test.
- **`sj test <ID>` skips unrelated broken test files; `sj verify` doesn't** (RUN-027,
  LOOP-108). The inner red/green loop gets the narrow build. `sj verify` first builds every
  test target once and reports a test file that doesn't compile by name, so a change that
  breaks another test file's build (a renamed function, a changed signature) is never
  `verify: ok`. Rejected: narrowing verify too (it would pass changes that break other tests'
  build, caught only by CI), and `cargo check --workspace --tests` in place of the build
  (measured about 10 s against 15.7 s for the full build, too small a gain for a check that
  differs from CI's).

## Risks / Trade-offs

- [A wrong target name fails the build with "no test target named …"] → the inference
  follows Cargo's own rules (declared `[[test]]` paths, `tests/<n>.rs`, `tests/<n>/main.rs`,
  and no inferred targets with `autotests = false`) and falls back to `--workspace` for
  anything else. The `autotests` fallback behaves as base does, so it has no scenario of its
  own (a test for it would pass on base); it is kept as a guard.
- [A mapped test in a crate outside the workspace (nested fixture, `exclude`)] → it now
  gets `-p <name>` and cargo fails loudly, where base silently didn't run it. Accepted for
  now; a follow-up can fall back to `--workspace` there.
