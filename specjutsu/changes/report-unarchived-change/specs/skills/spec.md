## ADDED Requirements

### Requirement: sj-apply expects the unarchived failure at its gate run
The gate step of the installed `sj-apply` skill SHALL say that an `unarchived` failure is expected
there, and that the change is archived with `sj-finish` after the final review.

#### Scenario: SKILL-142 The gate step explains the unarchived failure
- **WHEN** the `## Gate, once` section of the installed `sj-apply` skill is read
- **THEN** it says "An `unarchived` failure is expected here: `sj-finish` archives after the final review."

### Requirement: sj-finish names the setting for archiving after the merge
The archive step of the installed `sj-finish` skill SHALL tell a project that archives after the
merge to set `[gate] unarchived = "warn"` in `specjutsu.toml`.

#### Scenario: SKILL-145 sj-finish names the setting for archiving after the merge
- **WHEN** the `## 2. Archive` section of the installed `sj-finish` skill is read
- **THEN** it says "If the project archives after merge instead, set `[gate] unarchived = "warn"` in `specjutsu.toml` and do this step on the default branch once the PR has merged."
