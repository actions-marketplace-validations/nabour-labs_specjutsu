## ADDED Requirements

### Requirement: sj-apply expects the unarchived failure at its gate run
The gate step of the installed `sj-apply` skill SHALL say that an `unarchived` failure is expected
there, and that the change is archived with `sj-finish` after the final review.

#### Scenario: SKILL-142 The gate step explains the unarchived failure
- **WHEN** the `## Gate, once` section of the installed `sj-apply` skill is read
- **THEN** it says "An `unarchived` failure is expected here: `sj-finish` archives after the final review."
