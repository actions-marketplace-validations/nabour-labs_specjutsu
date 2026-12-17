## ADDED Requirements

### Requirement: Red-on-base runs tests in modules of a test target
A test in a file under `<package>/tests/<target>/`, where `<package>/tests/<target>/main.rs`
exists, SHALL NOT be reported as an inline test. The gate SHALL run it on base with
`--test <target>`, running only the target's tests under check, and SHALL take its result from
the test of that name in that file's module.

#### Scenario: GATE-124 A module test that fails its assertion on base is red:assert
- **WHEN** a change adds AUTH-004 with its test in `tests/it/auth.rs`, declared by `tests/it/main.rs`, and the test fails an assertion on base and passes at head
- **THEN** `sj gate --base main` prints `gate: pass — 1 scenario proven (1 red:assert)`

#### Scenario: GATE-125 A module test that passes on base fails the gate
- **WHEN** a change adds AUTH-004 with its test in `tests/it/auth.rs`, declared by `tests/it/main.rs`, and the test passes on base
- **THEN** the gate fails with reason `green-on-base AUTH-004 <test name>`

#### Scenario: GATE-126 Same-named tests in two modules are judged separately
- **WHEN** a change adds AUTH-004 with test `works` in `tests/it/a.rs`, which fails its assertion on base, and AUTH-005 with test `works` in `tests/it/b.rs`, which passes on base
- **THEN** the gate fails with `green-on-base AUTH-005 works` and reports no `green-on-base AUTH-004`

#### Scenario: GATE-127 Only the tests under check run on base
- **WHEN** a change adds AUTH-004 with its test in `tests/it/auth.rs`, and `tests/it/other.rs` holds an unchanged test that appends a line to a marker file each time it runs
- **THEN** after `sj gate --base main` the marker file has one line, from the head run

### Requirement: A missing test target on base is not proof
When cargo reports that the test target of a target test does not exist on base, the gate SHALL
report the test as `unverifiable <ID> <test name> (no test target \`<target>\` on base)` and
SHALL NOT record it as `red:compile`.

#### Scenario: GATE-128 A test whose target does not exist is unverifiable
- **WHEN** the package sets `autotests = false`, declares `[[test]]` `it` at `tests/it.rs`, and a change adds AUTH-004 with a test that passes on base in `tests/math.rs`, included by `mod math;` in `tests/it.rs`
- **THEN** the gate fails with `unverifiable AUTH-004 <test name> (no test target \`math\` on base)` and proves nothing

### Requirement: A compile failure is credited only to the modules that fail
When a test target with modules does not compile on base, the gate SHALL record `red:compile`
for the tests in the module files that do not compile, and SHALL run the tests of the other
modules on base without them. When the build fails outside the target's module files, the gate
SHALL report the target's tests as `unverifiable <ID> <test name> (<file> does not compile on base)`.

#### Scenario: GATE-129 A passing test is not proven by a sibling module's compile error
- **WHEN** a change adds AUTH-004 with its test in `tests/it/a.rs`, which calls a function that does not exist on base, and AUTH-005 with its test in `tests/it/b.rs`, which passes on base
- **THEN** the gate fails with `green-on-base AUTH-005 <test name>` and reports no failure for AUTH-004

#### Scenario: GATE-130 A shared helper that does not compile on base proves nothing
- **WHEN** a change adds AUTH-004 with a test in `tests/it/a.rs` that passes on base, and edits `tests/it/main.rs` to hold a helper that calls a function that does not exist on base
- **THEN** the gate fails with `unverifiable AUTH-004 <test name> (tests/it/main.rs does not compile on base)`

### Requirement: A module target is resolved and judged as Cargo builds it
The gate SHALL resolve a test file's target the way `sj test <ID>` does: from the nearest
package, preferring a module target `tests/<target>/main.rs` over a top-level one, and using the
`name` of a `[[test]]` declared at that `main.rs`. When a module target builds on base but its
binary ends without reporting a result for a test, the gate SHALL report the test as
`unverifiable <ID> <test name> (test target \`<target>\` ended on base before reporting a result)`
and SHALL NOT record it as `red:compile`.

#### Scenario: GATE-131 A sibling test that crashes the binary on base proves nothing
- **WHEN** a change adds AUTH-004 with a test in `tests/it/a.rs` that aborts the process on base, and AUTH-005 with a test in `tests/it/b.rs` that passes on base after sleeping 3 seconds
- **THEN** the gate fails with `unverifiable AUTH-005 <test name> (test target \`it\` ended on base before reporting a result)` and does not record AUTH-005 as `red:compile`

#### Scenario: GATE-132 A module in a folder named tests belongs to its target
- **WHEN** a change adds AUTH-004 with a test that passes on base in `tests/it/tests/math.rs`, declared by `mod tests { mod math; }` in `tests/it/main.rs`
- **THEN** the gate fails with reason `green-on-base AUTH-004 <test name>`

#### Scenario: GATE-133 A declared name for a module target is the one run on base
- **WHEN** the package sets `autotests = false`, declares `[[test]]` `integration` at `tests/it/main.rs`, and a change adds AUTH-004 with a test in `tests/it/auth.rs` that fails its assertion on base
- **THEN** `sj gate --base main` prints `gate: pass — 1 scenario proven (1 red:assert)`
