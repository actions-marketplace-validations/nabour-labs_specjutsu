## ADDED Requirements

### Requirement: sj test --affected runs what the branch's changes could break
`sj test --affected [--base <ref>]` SHALL take the files changed since the merge-base with the
base branch (`--base`, else the default `sj next` uses), committed, uncommitted or untracked, and
run, in each configured suite:
- for a Cargo suite, `cargo test` with `-p <member>` for each workspace member that holds a changed
  file and each member that depends on one of them, directly or through other members; or with
  `--workspace` when a changed file is the workspace's root `Cargo.toml` or `Cargo.lock`, a
  `rust-toolchain` or `rust-toolchain.toml` file at its root, or under its root `.cargo/`;
- for any other suite, the whole suite when a changed file is in its package, and nothing
  otherwise.
It SHALL print `affected: <names>` before the results, naming the Cargo members in name order (or
`workspace`) and the other suites as `<package>:<runner>`, joined with `, `. When nothing is
affected it SHALL print `test: nothing affected since <base>`, run nothing, write no ledger
record and exit 0. With `--json` it SHALL print neither line: the JSON output SHALL have an
`affected` array of the same names, empty when nothing is affected. Only suites `specjutsu.toml`
configures count: with no Cargo suite, no Cargo member is looked for. `--affected` SHALL NOT be
given with a scope.

#### Scenario: RUN-053 A changed crate runs with its dependents
- **WHEN** a Cargo workspace has members `core`, `cli` (depends on `core`) and `web`, and `core/src/lib.rs` changed since the merge-base without being committed, and `sj test --affected` runs
- **THEN** it prints `affected: cli, core`, the tests of `core` and `cli` run, and no test of `web` runs

#### Scenario: RUN-054 A root lock file change runs the workspace
- **WHEN** only `Cargo.lock` changed since the merge-base and `sj test --affected` runs
- **THEN** it prints `affected: workspace` and the tests of `core`, `cli` and `web` run

#### Scenario: RUN-055 Another runner's suite runs only when its package changed
- **WHEN** `specjutsu.toml` has packages `app` and `site`, each with a non-Cargo suite and no Cargo suite, the repository root also has a `Cargo.toml`, a file under `app/` changed, and `sj test --affected` runs
- **THEN** it prints exactly `affected: app:<runner>` with `app`'s runner, `app`'s suite runs and `site`'s does not

#### Scenario: RUN-056 Nothing changed runs nothing
- **WHEN** no file changed since the merge-base with `main`, and `sj test --affected` runs
- **THEN** it prints `test: nothing affected since main`, runs no test, writes no ledger record and exits 0; with `--json` it prints a JSON document whose `affected` is `[]`, and exits 0

#### Scenario: RUN-057 The JSON output lists what is affected
- **WHEN** `core/src/lib.rs` changed in the workspace of RUN-053, and `sj test --affected --json` runs
- **THEN** stdout is one JSON document whose `affected` is `["cli", "core"]`, and no `affected:` line is printed
