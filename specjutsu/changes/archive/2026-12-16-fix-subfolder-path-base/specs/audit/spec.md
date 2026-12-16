## ADDED Requirements

### Requirement: The audit reads a subfolder project's files from its root
The audit SHALL match changed files to test files relative to the project root, so a project in a subfolder of its repository is audited like one at the top.

#### Scenario: AUDIT-080 A weakened test is found in a subfolder project
- **WHEN** the project is in `pkg/` and the change removes the only assertion of `math_001_one` in `tests/one.rs`
- **THEN** `sj audit --base main`, run in `pkg/`, reports `weakened-test tests/one.rs › math_001_one (1 → 0 assertions)` and exits 1
