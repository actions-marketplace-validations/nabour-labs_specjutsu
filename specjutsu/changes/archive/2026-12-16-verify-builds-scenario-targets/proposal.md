## Why

`sj verify` runs each of a change's scenarios with `sj test <ID>`, and every such run builds
the whole workspace's tests with `cargo test --workspace --no-run` before filtering by test
name. In a workspace with many integration-test files, every binary is relinked after any
library change. In this repository, with 96 test files in the CLI crate, that build takes
about 51 s after touching `sj-core`. Building only the two files that hold a change's tests
takes 3 to 9 s. The same cost hits `sj test <ID>` in every Rust project that uses specjutsu.

## What Changes

- A scenario-scoped Cargo run (`sj test <ID>`, and each scenario `sj verify` runs) builds and
  runs only the integration-test targets that hold the scenario's mapped tests:
  `-p <package> --test <target>` for each, instead of `--workspace`.
- It falls back to `--workspace`, as today, when any mapped test lives outside an
  integration-test target (a unit test in `src/`, a doctest, a bench or an example) or when
  the mapped tests span more than one package.
- A test file elsewhere that fails to compile no longer turns `sj test <ID>` into a build
  failure. `sj verify` still builds every test target once first and reports such a file as
  `build-failed <file>`, so a change that breaks another file's build is never `verify: ok`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `run`: scenario-scoped Cargo runs build only the targets they need.
- `loop`: `sj verify` gets the narrower build through its scenario runs.

## Impact

- `crates/sj-core/src/run/mod.rs` (`resolve`, the Cargo target selection).
- No change to `sj gate`, `sj test` without a scenario scope, the ledger or the output format.
