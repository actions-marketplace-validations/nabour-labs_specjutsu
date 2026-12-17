## ADDED Requirements

### Requirement: The implementer runs the affected tests
The installed `sj-apply/implementer-prompt.md` and `sj-apply/writing-good-tests.md` SHALL tell
the agent to run `sj test --affected` to check nothing else broke, not the package's tests.

#### Scenario: SKILL-040 The implementer checks with sj test --affected
- **WHEN** the installed `implementer-prompt.md` and `writing-good-tests.md` are read
- **THEN** both name `sj test --affected`, and neither says to run the package's tests
