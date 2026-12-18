## ADDED Requirements

### Requirement: The test-drift replay of a vitest suite is checked end to end
The test-drift replay SHALL run a vitest suite's `setup` command first and the suite's runner
on the scenario's tests as its last `test(<ID>)` commit left them, and SHALL fail a test that
does not pass on head's code as `test-weakened`.

#### Scenario: GATE-173 [keep] A vitest test that still passes on head's code passes the gate
- **WHEN** `test(AUTH-004): red` adds a vitest test of AUTH-004 that fails on `src/auth.ts`, `feat(AUTH-004): green` fixes it, a later commit adds a comment line to the test file and one to `src/auth.ts`, leaving every assertion and the fix, and `sj gate --base main` runs with a fake `pnpm` whose vitest run fails unless `pnpm install` ran first
- **THEN** it exits 0 with `gate: pass`

#### Scenario: GATE-174 [keep] A vitest test weakened after its red commit fails the gate
- **WHEN** the setup of GATE-173 has a later commit that reverts `src/auth.ts` to the buggy code and rewrites the test to expect the buggy result, so the test as red left it fails on head's code
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`

#### Scenario: GATE-175 [keep] A vitest run that dies before reporting the test is weakened
- **WHEN** the setup of GATE-173 has a later commit that adds a comment line to the test file and makes `src/auth.ts` crash the runner before its report names AUTH-004's test
- **THEN** `sj gate --base main` exits 1 with `fail    test-weakened AUTH-004`
