## ADDED Requirements

### Requirement: A target-scoped Cargo run records only the scenarios its targets hold
When a scenario-scoped Cargo run builds only some integration-test targets (`--test <name>`), each
ledger record of a test in that run SHALL carry only the IDs of scenarios mapped to a test of that
name in the files of the scenario being run. A scenario whose same-named test lives only in other
files SHALL NOT get a record from that run. A run that builds the whole workspace SHALL record the
IDs as before.

#### Scenario: RUN-052 A same-named test in another binary doesn't record for its scenario
- **WHEN** package `app` has test `works` in `tests/a.rs`, mapped to AUTO-007, and test `works` in `tests/b.rs`, mapped to AUTO-008, and `sj test AUTO-008` runs only `--test b`
- **THEN** the run's ledger record for `works` has ids `["AUTO-008"]`, and no record of that run names AUTO-007
