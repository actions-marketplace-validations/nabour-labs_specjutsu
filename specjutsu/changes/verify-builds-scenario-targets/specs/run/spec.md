## ADDED Requirements

### Requirement: A scenario run builds only its tests' Cargo targets
When `sj test <ID>` runs a Cargo suite and every test mapped to the scenario is in an
integration-test target of one package (`<package>/tests/<name>.rs`,
`<package>/tests/<name>/main.rs`, or a `[[test]]` the package's `Cargo.toml` declares, by its
declared `name`), it SHALL build and run only those targets, as
`cargo test -p <package> --test <name>` for each target. A file under `tests/` is not such a target when the package sets `autotests = false` and
does not declare it. When any mapped test is in another
kind of target (a unit test under `src/`, a bench or an example), or the mapped tests are in
more than one package, it SHALL build the whole workspace as before.

#### Scenario: RUN-027 A broken unrelated test file doesn't stop a scenario run
- **WHEN** package `app` has `tests/a.rs` with passing test `foo_001_adds`, mapped to FOO-001, and `tests/b.rs`, which does not compile, and `sj test FOO-001` runs
- **THEN** the run passes, reports `foo_001_adds` as passed, and reports no build failure

#### Scenario: RUN-028 Tests in two targets of one package both run
- **WHEN** package `app` has passing test `foo_001_adds` in `tests/a.rs` and passing test `foo_001_subtracts` in `tests/c/main.rs`, both mapped to FOO-001, and `tests/b.rs`, which does not compile, and `sj test FOO-001` runs
- **THEN** the run passes and reports both `foo_001_adds` and `foo_001_subtracts` as passed

#### Scenario: RUN-029 A unit test in src builds the whole workspace
- **WHEN** FOO-001 maps to passing test `foo_001_adds` in `src/lib.rs` of package `app`, `tests/b.rs` does not compile, and `sj test FOO-001` runs
- **THEN** the run reports a build failure naming `tests/b.rs`, as a whole-workspace build does

#### Scenario: RUN-030 Tests in two packages build the whole workspace
- **WHEN** FOO-001 maps to passing tests in `app/tests/a.rs` and `lib/tests/a.rs`, `app/tests/b.rs` does not compile, and `sj test FOO-001` runs
- **THEN** the run reports a build failure naming `app/tests/b.rs`

#### Scenario: RUN-031 A declared test target is built by its declared name
- **WHEN** package `app`'s `Cargo.toml` declares `[[test]]` with `name = "integration"` and `path = "checks/all.rs"`, FOO-001 maps to passing test `foo_001_adds` in `checks/all.rs`, `tests/b.rs` does not compile, and `sj test FOO-001` runs
- **THEN** the run passes and reports `foo_001_adds` as passed

#### Scenario: RUN-032 With autotests off, an undeclared tests file builds the whole workspace
- **WHEN** package `app` sets `autotests = false` and declares no `[[test]]`, FOO-001 maps to test `foo_001_adds` in `tests/a.rs`, `tests/b.rs` does not compile, and `sj test FOO-001` runs
- **THEN** the run builds the whole workspace: it reports no build failure and no `no test target named` error
