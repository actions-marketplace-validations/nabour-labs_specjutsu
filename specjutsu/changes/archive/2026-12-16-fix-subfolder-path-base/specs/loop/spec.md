## ADDED Requirements

### Requirement: The loop lists a subfolder project's files from its root
`sj verify` and `sj next` SHALL read changed files relative to the project root and leave out files outside it, so a project in a subfolder of its repository gets the same results as one at the top.

#### Scenario: LOOP-120 sj next lists changed files relative to the project root
- **WHEN** the project is in `pkg/`, the branch commits `src/lib.rs` and `tests/two.rs`, `src/scratch.rs` is untracked, and `other/notes.md` beside the project changed
- **THEN** the `files` section of `sj next` lists `src/lib.rs`, `src/scratch.rs` and `tests/two.rs`, and no path that starts with `pkg/` or `other/`

#### Scenario: LOOP-121 sj verify passes a subfolder project whose base has specs
- **WHEN** the project is in `pkg/`, the base holds `openspec/specs/math/spec.md` with MATH-001, and the branch's MATH-002 is proven red then green
- **THEN** `sj verify`, run in `pkg/`, ends with `verify: ok`
