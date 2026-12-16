## Why

specjutsu's specs, test runs and red-on-base gate are already language-neutral, but test
discovery is not. `sj trace` links a test to a scenario by reading the test file, and it
only has readers for Rust, JS/TS and Python. A generic `junit` suite picks one of those by
file extension and silently skips every other file, so a `*_test.go` file (or Kotlin, C#,
Ruby, Lua…) contributes no tests at all.

`sj adopt` makes it worse: a package whose only manifest is `go.mod`, `Gemfile`,
`pom.xml` or `build.gradle(.kts)` is left out of the config entirely, so every change to
it fails the gate as unspecified source with no suite to run.

## What Changes

- A generic test reader: for a test file in a `junit` suite that no dedicated reader
  handles, find tests with a test-name pattern and link them through `spec: ID` comments
  written with any line-comment marker (`//`, `#`, `--`, `;`), or through IDs in the name.
- A `junit` suite can set `test_pattern`, a regex whose one capture group is the test's
  name; a built-in default covers `func`, `fun`, `def`, `fn` and `function` declarations.
- `sj adopt` writes a `junit` suite with placeholder `command` and `report` for a package
  found only through `go.mod`, `Gemfile`, `pom.xml`, `build.gradle` or `build.gradle.kts`,
  with that language's test globs, and prints a note naming it.
- `sj doctor` flags a `junit` suite that still holds adopt's placeholders.
- Out of scope, for its own change: linking tests from the names in a JUnit report.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `trace`: a generic reader for test files in other languages.
- `config`: `test_pattern` on junit suites; adopt detects Go, Ruby and JVM packages; doctor
  flags placeholder suites.
- `run`: a Go test's JUnit case joins the test found by the generic reader.

## Impact

- `crates/sj-core/src/testscan/` (new generic reader, dispatch in `Placer::place`).
- `crates/sj-core/src/config.rs` (`test_pattern` field, validation, TOML output).
- `crates/sj-core/src/adopt.rs`, `crates/sj-core/src/doctor.rs`.
- Docs: `site/manual.html`, `README.md`, `CHANGELOG.md`.
- No new dependencies.
