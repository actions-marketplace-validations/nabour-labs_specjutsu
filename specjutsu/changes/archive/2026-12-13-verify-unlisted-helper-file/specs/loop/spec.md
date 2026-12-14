## MODIFIED Requirements

### Requirement: sj verify reports the gate's audit and drift findings
`sj verify` SHALL run the same test audit as `sj gate` (AUDIT-013), without registry lookups, over the same range: the merge-base with the default branch to the working tree, for every changed test file on the branch, whichever change or scenarios it was asked about. Each audit failure SHALL be a problem with the gate's line, followed by its fix hint and, for a kind a reason can excuse, its `Specjutsu-Allow:` trailer. Each audit warning SHALL be a verify warning. A finding allowed by a `Specjutsu-Allow:` trailer with a reason SHALL NOT be a problem. `sj verify` SHALL also run the gate's drift check: each finding that fails the gate SHALL be a problem with the gate's reason, and each finding the gate prints as a warning SHALL be a verify warning.

#### Scenario: LOOP-100 Verify fails on a test that asserts only through an unlisted helper
- **WHEN** the change adds MATH-001, whose test `math_001_two_plus_two_is_four` in `tests/math.rs` asserts only by calling a helper `common::check` defined in `tests/common/mod.rs` and not listed in `[audit] assert_helpers`, and the test was recorded red, then green
- **THEN** `sj verify` prints `assertion-free-test tests/math.rs › math_001_two_plus_two_is_four` followed by `fix: assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers``, does not print `verify: ok`, and exits 1

#### Scenario: LOOP-101 Verify audits tests outside the change's scenarios
- **WHEN** the branch adds `#[ignore]` to `parses_empty_input` in `tests/parse.rs`, a test linked to no scenario of the change, and every scenario of the change is proven
- **THEN** `sj verify add-numbers` prints `skipped-test tests/parse.rs › parses_empty_input` followed by its fix hint and a `Specjutsu-Allow: skipped-test tests/parse.rs › parses_empty_input — <reason>` trailer, and exits 1

#### Scenario: LOOP-102 An allowed audit finding does not fail verify
- **WHEN** the branch from LOOP-101 also adds `#[ignore]` to `parses_whitespace` in `tests/parse.rs`, and has a commit with the trailer `Specjutsu-Allow: skipped-test tests/parse.rs › parses_empty_input — flaky on Windows, tracked in #88`
- **THEN** `sj verify add-numbers` prints `skipped-test tests/parse.rs › parses_whitespace`, prints no line naming `parses_empty_input`, and exits 1

#### Scenario: LOOP-105 An audit warning is a verify warning
- **WHEN** every scenario of the change is proven, the branch changes `src/lib.rs`, and in the existing test `doubles_two` in `tests/math.rs` it changes `assert_eq!(fx::double(2), 4)` to `assert_eq!(fx::double(2), 5)`
- **THEN** `sj verify` prints the warning `warn    rewritten-expectation tests/math.rs › doubles_two: 4 → 5`, prints `verify: ok` and exits 0

#### Scenario: LOOP-103 Verify never looks up package registries
- **WHEN** the change from LOOP-100 also adds a dependency `left-padd` to `Cargo.toml`, a name no registry has
- **THEN** `sj verify` prints `assertion-free-test tests/math.rs › math_001_two_plus_two_is_four`, prints no `unknown-package` or `new-package` line, makes no registry lookup, and exits 1

#### Scenario: LOOP-104 Verify reports drift the way the gate does
- **WHEN** every scenario of the change is proven and the change has one `code-drift` for AUTH-003 at `src/auth.rs:15`, once with default config and once with `[drift] fail = true`
- **THEN** the first `sj verify` prints `verify: ok` with the warning `warn    code-drift AUTH-003 …` and exits 0, and the second prints `code-drift AUTH-003 src/auth.rs:15` as a problem and exits 1
