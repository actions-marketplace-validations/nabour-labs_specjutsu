## ADDED Requirements

### Requirement: A junit suite can set its test-name pattern
A `junit` suite SHALL accept `test_pattern`, a regular expression with exactly one capture
group, which the generic test reader uses to find tests and their names. Loading the config
SHALL fail when the pattern does not compile, has a capture-group count other than one, or is
set on a suite whose runner is not `junit`.

#### Scenario: CONF-064 A test_pattern without one capture group is rejected
- **WHEN** package `go/sdk` has a junit suite with `test_pattern = 'func Test\w+'`
- **THEN** `sj doctor` prints an error naming `go/sdk` and saying `test_pattern` needs exactly one capture group, and exits 1

#### Scenario: CONF-065 test_pattern is only for junit suites
- **WHEN** package `apps/api` has a vitest suite with `test_pattern = '^it\("(.+)"'`
- **THEN** `sj doctor` prints an error naming `apps/api` and saying `test_pattern` is only for the junit runner, and exits 1

#### Scenario: CONF-066 test_pattern round-trips through the config file
- **WHEN** a config with a junit suite holding `test_pattern = '^\s*it\s+"([^"]+)"'` is loaded and written back
- **THEN** the written file holds the same `test_pattern` line

### Requirement: Adopt writes a placeholder junit suite for packages with no built-in runner
`sj adopt` SHALL treat a directory holding `go.mod`, `Gemfile`, `pom.xml`, `build.gradle` or
`build.gradle.kts` as a package and give it a `junit` suite with
`command = "TODO: a command that writes a JUnit report"` and `report = "TODO-junit.xml"`, and
the test globs for its language under the package: Go `**/*_test.go`; Ruby
`spec/**/*_spec.rb` and `test/**/*_test.rb`; Maven and Gradle `src/test/**/*.java` and
`src/test/**/*.kt`. It SHALL print `placeholder: set command and report for <path>:junit`
for each such suite. For a `pom.xml` or Gradle package it SHALL also print
`java: set test_pattern for <path>:junit to find Java tests`, since the default pattern finds
no Java method.

#### Scenario: CONF-067 Adopt a Go module
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml` and `go/sdk/go.mod`
- **THEN** the printed config has package `go/sdk` with sources `go/sdk/**` and a junit suite with tests `go/sdk/**/*_test.go`, `command = "TODO: a command that writes a JUnit report"` and `report = "TODO-junit.xml"`, and it prints `placeholder: set command and report for go/sdk:junit`

#### Scenario: CONF-068 Adopt a Ruby and a Gradle package
- **WHEN** `sj adopt --dry-run` runs in a repository with `apps/web/Gemfile` and `services/billing/build.gradle.kts`
- **THEN** package `apps/web` has a junit suite with tests `apps/web/spec/**/*_spec.rb` and `apps/web/test/**/*_test.rb`, and package `services/billing` has a junit suite with tests `services/billing/src/test/**/*.java` and `services/billing/src/test/**/*.kt`

#### Scenario: CONF-070 Adopt says Java tests need a pattern
- **WHEN** `sj adopt --dry-run` runs in a repository with `services/billing/pom.xml` and `apps/web/Gemfile`
- **THEN** it prints `java: set test_pattern for services/billing:junit to find Java tests` and no such line for `apps/web`

## MODIFIED Requirements

### Requirement: sj doctor checks the setup
`sj doctor` SHALL report, one line each: config errors, packages without a runner, runners whose executable is not installed, `junit` suites whose `command` or `report` is still adopt's placeholder, and spec-root folders that are missing. It SHALL exit 0 when it finds nothing and 1 otherwise.

#### Scenario: CONF-011 Doctor reports a missing runner executable
- **WHEN** package `python/worker` uses runner `pytest` and `pytest` cannot be run (neither directly nor through `uv run`)
- **THEN** `sj doctor` prints `missing runner pytest (python/worker)` and exits 1

#### Scenario: CONF-069 Doctor flags a placeholder junit suite
- **WHEN** package `go/sdk` has a junit suite whose `command` is `TODO: a command that writes a JUnit report`
- **THEN** `sj doctor` prints `placeholder junit suite: go/sdk (set command and report)` and exits 1
