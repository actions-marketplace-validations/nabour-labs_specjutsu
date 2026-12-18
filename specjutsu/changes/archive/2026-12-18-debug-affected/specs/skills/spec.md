## ADDED Requirements

### Requirement: sj-debug checks a fix with sj test --affected
The installed `sj-debug/SKILL.md` SHALL tell the agent to run `sj test --affected`, not the
package's tests, to check that a fix broke nothing else. It SHALL keep `sj test <package>` as
a way to reproduce a bug.

#### Scenario: SKILL-054 sj-debug checks the fix with sj test --affected
- **WHEN** the installed `sj-debug/SKILL.md` is read
- **THEN** it names `sj test --affected` for checking that nothing else broke, says nothing about running `sj test <package>` for that, and still names `sj test <package>` for reproducing the bug
