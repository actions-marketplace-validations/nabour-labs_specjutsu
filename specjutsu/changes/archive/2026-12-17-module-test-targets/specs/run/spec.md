## ADDED Requirements

### Requirement: A scenario run builds the target that owns a test module
When a mapped test's file is under `<package>/tests/<target>/` and
`<package>/tests/<target>/main.rs` exists, `sj test <ID>` SHALL treat the file as part of the
integration-test target `<target>` and build and run it as `cargo test -p <package> --test <target>`.

#### Scenario: RUN-058 A test in a module of a test target runs with that target
- **WHEN** package `app` has `tests/it/main.rs` declaring `mod math;`, passing test `foo_001_adds` in `tests/it/math.rs` mapped to FOO-001, and `tests/b.rs`, which does not compile, and `sj test FOO-001` runs
- **THEN** the run passes, reports `foo_001_adds` as passed, and reports no build failure
