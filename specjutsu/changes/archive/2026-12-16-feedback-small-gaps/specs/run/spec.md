## ADDED Requirements

### Requirement: The summary says when parametrised cases were folded
When a JUnit-reporting suite reports several cases for one traced test (`it.each`,
`test.each`, pytest `parametrize`), `sj test` SHALL count that test once and SHALL add
`(<n> runner cases: each .each/parametrize test counts once)` to the summary line, where
`<n>` is the number of cases the runners reported. When no case was folded the summary
SHALL stay as it is. `sj test --json` SHALL carry the number of runner cases as `cases`.

#### Scenario: RUN-050 Folded .each cases are explained in the summary
- **WHEN** a vitest suite reports three passing cases of `it.each([1, 2, 3])("RUN-900 adds %i")` and one other passing test
- **THEN** `sj test` prints `test: pass — 2 passed (4 runner cases: each .each/parametrize test counts once)`

#### Scenario: RUN-051 JSON output carries the runner's case count
- **WHEN** `sj test --json` runs the same suite
- **THEN** the JSON object has `"passed": 2` and `"cases": 4`
