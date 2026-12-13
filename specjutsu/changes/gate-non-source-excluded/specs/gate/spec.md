## MODIFIED Requirements

### Requirement: Exemption failures say how to exempt
The `unspecified change` failure SHALL carry a fix hint that says to add or change a scenario
for the files, or to exempt the change with the commit trailer `Specjutsu-Exempt: <kind> — <why>`
or an `Exempt:` line in the change's `proposal.md`, and SHALL list the valid kinds. It SHALL also
say that files with no behaviour to test, such as infrastructure, generated or build files, can
be listed in `non_source` in `specjutsu.toml`. The failure line itself SHALL stay
`unspecified change: <files>`. An unknown exemption kind SHALL be reported with the valid kinds,
and `sj gate --help` SHALL list them.

#### Scenario: GATE-090 An unspecified change shows how to exempt it
- **WHEN** the change edits `src/auth.rs`, adds or modifies no scenario and declares no exemption, and `sj gate --base main` runs
- **THEN** the output has the line `fail    unspecified change: src/auth.rs` followed by a `fix:` line containing `Specjutsu-Exempt: <kind> — <why>`, `kinds: refactor, docs, config, chore, spike` and `for files with no behaviour to test (infrastructure, generated or build files), list them in non_source in specjutsu.toml`

#### Scenario: GATE-091 An unknown exemption kind lists the valid kinds
- **WHEN** a commit carries the trailer `Specjutsu-Exempt: hotfix — urgent`
- **THEN** the gate fails with reason ``unknown exemption `hotfix` (kinds: refactor, docs, config, chore, spike)``

#### Scenario: GATE-092 The gate's help lists the exemption kinds
- **WHEN** `sj gate --help` runs
- **THEN** the output lists `refactor`, `docs`, `config`, `chore` and `spike` and shows `Specjutsu-Exempt: <kind> — <reason>`

## ADDED Requirements

### Requirement: Files excluded by non_source are reported
When changed files match the project's `non_source` globs and would otherwise be implementation
files, the gate SHALL print one `info` line with their count and paths, sorted, so an exclusion
is never silent. Files left out by the built-in rules (tests, docs, manifests, configuration),
by suite test and support globs, or by package `sources` SHALL NOT be listed. With no such files
it SHALL print no line. The line SHALL NOT change the result or exit code. `--json` SHALL list the
files under `excluded`, left out when empty.

#### Scenario: GATE-093 Excluded files are listed on a passing gate
- **WHEN** `specjutsu.toml` has `non_source = ["sst.config.ts", "**/sst-env.d.ts"]` and a change edits only `sst.config.ts`, `sst-env.d.ts` and `apps/admin/sst-env.d.ts`
- **THEN** the gate passes with `gate: pass — no changed scenarios to prove` and prints `info    excluded 3 files by non_source: apps/admin/sst-env.d.ts, sst-env.d.ts, sst.config.ts`

#### Scenario: GATE-094 Built-in non-source files are not listed as excluded
- **WHEN** `specjutsu.toml` has `non_source = ["**/*.md", "Cargo.toml", "infra/**"]` and a change edits only `README.md`, `Cargo.toml` and `infra/main.tf`
- **THEN** the gate passes and prints `info    excluded 1 file by non_source: infra/main.tf`, leaving out `README.md` and `Cargo.toml`, which the built-in rules already treat as non-source
