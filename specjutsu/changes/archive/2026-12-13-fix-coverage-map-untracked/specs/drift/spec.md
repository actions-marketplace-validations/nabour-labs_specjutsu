## ADDED Requirements

### Requirement: The map's own file doesn't make it out of date
Whether the map is up to date SHALL depend on the working tree without `.specjutsu/coverage-map.json`, whether or not git ignores that file.

#### Scenario: DRIFT-013 A map git doesn't ignore is not rebuilt
- **WHEN** `.gitignore` covers only `.specjutsu/ledger/` and `sj coverage map` runs twice with no edit in between
- **THEN** the second run runs no test and prints `coverage map up to date`

#### Scenario: DRIFT-014 [keep] An edit makes the map out of date
- **WHEN** `sj coverage map` runs, `src/lib.rs` is edited, and `sj coverage map` runs again
- **THEN** the second run runs the scenarios' tests again
