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
- **A broken unrelated test file no longer fails a scenario run** (RUN-027, LOOP-108). This is
  the point of the change: verify judges the change's scenarios. CI's full `cargo test`, and
  `sj gate`, still build everything and catch the broken file. Rejected: building everything
  anyway to catch it, which is the cost being removed.

## Risks / Trade-offs

- [A wrong target name fails the build with "no test target named …"] → fall back to
  `--workspace` when the computed target isn't among the package's test targets.
- [Agents relying on verify to catch unrelated breakage] → documented; the gate and CI still do.
