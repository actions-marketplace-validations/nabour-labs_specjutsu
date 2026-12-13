## ADDED Requirements

### Requirement: The sj-verify skill names non_source as a fix for unspecified changes
The sj-verify skill's table of problem lines SHALL give, for `unspecified change`, three
fixes: add a scenario, add an exemption with the user's OK, or list files that hold no
behaviour (infrastructure, generated or build files) in `non_source` with the user's OK.

#### Scenario: SKILL-033 sj-verify offers non_source for files with no behaviour
- **WHEN** the generated sj-verify skill is read
- **THEN** its `unspecified change: <files>` row says to add a scenario, or with the user's OK an exemption or a `non_source` entry for files with no behaviour to test
