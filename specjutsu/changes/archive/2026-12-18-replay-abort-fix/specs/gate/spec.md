## ADDED Requirements

### Requirement: A replay that ends a module test target early stops the gate
When the test-drift replay of a scenario's tests in a module of a test target ends the test
binary before it reports a result for them, the gate SHALL exit 2 with a message naming
`test-drift`, the scenario and the test target, and SHALL NOT pass the scenario.

#### Scenario: GATE-170 A replay that aborts a module test binary stops the gate
- **WHEN** `test(AUTH-004): red` adds a test of AUTH-004 in `tests/it/a.rs`, declared by `mod a;` in `tests/it/main.rs`, a later commit makes `add(2, 2)` abort and rewrites the test to call `add(1, 1)`, and `sj gate --base main` runs
- **THEN** it exits 2 with a message naming `test-drift`, `AUTH-004` and `it`, and prints no `gate: pass`

#### Scenario: GATE-171 [keep] A module test that panics on head's code is still weakened
- **WHEN** the setup of GATE-170 makes `add(2, 2)` panic instead of abort
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`

#### Scenario: GATE-172 [keep] A plain test target that aborts on head's code is still weakened
- **WHEN** the setup of GATE-170 puts the test in `tests/auth.rs` instead of a module of a target
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`
