## Why

sj assumes one test file is one Cargo test binary: `tests/math.rs` runs as `--test math`. A test
in a module of a larger binary, `tests/it/math.rs` under `tests/it/main.rs`, is rejected by the
gate as an inline test and makes `sj test <ID>` build the whole workspace. That blocks merging
sj-cli's 102 test files into one binary, which roughly halves its test run by letting all tests
run in parallel.

The same assumption fails open today. When the target sj derives from a file name doesn't exist
(a file included as a module of a declared `[[test]]`), cargo's "no test target" error is read
as a compile failure, so a test that already passes on base is proven `red:compile`.

## What Changes

- `sj test <ID>` runs a test in `tests/<target>/<module>.rs` with `--test <target>`.
- `sj gate` runs such a test on base with `--test <target>`, filtered to the target tests, and
  joins each result by module as well as by name.
- A test target that doesn't exist on base makes its tests `unverifiable` instead of `red:compile`.
- In a module target, a compile failure on base is credited only to the modules that don't
  compile. A failure outside the modules (`main.rs`, a shared helper) makes the tests `unverifiable`.

## Capabilities

### Modified Capabilities

- `gate`: red-on-base for tests in module test targets.
- `run`: scenario-scoped runs of tests in module test targets.

## Impact

`crates/sj-core/src/gate.rs`, `crates/sj-core/src/run/mod.rs`, `crates/sj-runners/src/cargo.rs`,
README.md, site/manual.html. No config or CLI flag changes. No tests are moved.
