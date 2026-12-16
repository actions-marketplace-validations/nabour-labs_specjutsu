## ADDED Requirements

### Requirement: sj verify builds every test target once, then runs scenarios narrowly
`sj verify` SHALL build the whole workspace's tests once (`cargo test --workspace --no-run`)
before it runs the change's scenarios, and SHALL report a test file that fails to compile as
the problem `build-failed <file>`, whether or not a scenario of the change uses it. It SHALL
then run each scenario through the same scenario-scoped selection as `sj test <ID>`.

#### Scenario: LOOP-109 verify names a broken test file the change doesn't use
- **WHEN** an open change adds FOO-001, its test `foo_001_adds` in `tests/a.rs` has a red run and now passes, `tests/b.rs`, which no scenario of the change uses, does not compile, and `sj verify` runs
- **THEN** it prints a problem line `build-failed tests/b.rs` and does not print `verify: ok`

#### Scenario: LOOP-110 A workspace member's broken test file is named from the workspace root
- **WHEN** the repository root is a Cargo workspace with members `crates/x` and `crates/y`, both configured as packages with Cargo suites, an open change's FOO-001 test passes after a red run, `crates/x/tests/b.rs` does not compile, and `sj verify` runs
- **THEN** it prints exactly one problem line `build-failed crates/x/tests/b.rs` and does not print `verify: ok`

#### Scenario: LOOP-111 A failed build with no file location is still a problem
- **WHEN** an open change's FOO-001 test passes after a red run, and the workspace's `Cargo.toml` is then changed so that `cargo test --workspace --no-run` fails with an error that names no source file, and `sj verify` runs
- **THEN** it prints a problem line `build-failed . <error>`, where `<error>` is cargo's first `error` line, with one space between the parts, and does not print `verify: ok`
