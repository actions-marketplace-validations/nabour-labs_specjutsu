## ADDED Requirements

### Requirement: A project in a subfolder of its repository is gated like one at the top
The gate SHALL read every path from git relative to the project root (the folder that holds `specjutsu.toml`): changed files, untracked files, the base tree and the base copy of each file. Files outside the project root SHALL NOT count as changed. Red-on-base SHALL run in the project's folder of the base checkout.

#### Scenario: GATE-120 The gate reads the base's spec files in a subfolder project
- **WHEN** the project is in `pkg/`, the base holds `openspec/specs/math/spec.md` with MATH-001 and its test, and the branch adds MATH-002, its test `tests/two.rs` and `two()` in `src/lib.rs`
- **THEN** `sj gate --base main`, run in `pkg/`, prints `gate: pass — 1 scenario proven (1 red:compile)`, as it does with the same project at the top of its repository

#### Scenario: GATE-121 An unspecified source change is named relative to the project root
- **WHEN** the project is in `pkg/` and the branch changes no scenario, only adds `src/extra.rs`, committed, and `src/scratch.rs`, untracked
- **THEN** `sj gate --base main` fails with `unspecified change: src/extra.rs, src/scratch.rs`

#### Scenario: GATE-122 Files outside the project folder are not the project's changes
- **WHEN** the project is in `pkg/` and the branch changes no scenario, only `other/src/lib.rs` beside the project in the repository
- **THEN** `sj gate --base main`, run in `pkg/`, passes and does not mention `other/src/lib.rs`

#### Scenario: GATE-123 [keep] A project at the top of its repository is gated as before
- **WHEN** the GATE-120 and GATE-121 repositories are built with the project at the top of the repository
- **THEN** `sj gate --base main` prints `gate: pass — 1 scenario proven (1 red:compile)` for the first, and fails with `unspecified change: src/extra.rs, src/scratch.rs` for the second
