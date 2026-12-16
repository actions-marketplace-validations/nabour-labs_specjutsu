## ADDED Requirements

### Requirement: sj verify builds only the targets of the change's scenarios
`sj verify` SHALL run each scenario through the same scenario-scoped selection as
`sj test <ID>`, so a Cargo test target that holds none of the change's tests is not built.

#### Scenario: LOOP-108 verify passes when only an unrelated test file is broken
- **WHEN** an open change adds FOO-001, its test `foo_001_adds` in `tests/a.rs` has a red run and now passes, `tests/b.rs`, which no scenario of the change uses, does not compile, and `sj verify` runs
- **THEN** it prints `verify: ok`
