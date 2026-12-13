## ADDED Requirements

### Requirement: sj verify lists files excluded by non_source
`sj verify` SHALL print the gate's `excluded <n> files by non_source` info line when changed
files match `non_source`, and `--json` SHALL list them under `excluded`. The line SHALL NOT count
as a problem: with no problems `sj verify` still prints `verify: ok` and exits 0.

#### Scenario: LOOP-091 Verify lists excluded files and still passes
- **WHEN** `specjutsu.toml` has `non_source = ["infra/**"]`, the branch edits only `infra/main.tf`, and `sj verify` runs
- **THEN** it prints `info    excluded 1 file by non_source: infra/main.tf` and `verify: ok`, and exits 0
