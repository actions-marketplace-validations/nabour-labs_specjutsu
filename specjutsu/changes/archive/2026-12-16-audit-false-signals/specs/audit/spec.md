## MODIFIED Requirements

### Requirement: Added skip and focus markers are reported
For a test present at base and at head, the audit SHALL report `skipped-test` when a skip marker was added (`#[ignore]`; `.skip`, `.todo`, `.fixme`, `xit`, `xdescribe`, `xtest`; `@pytest.mark.skip`, `@pytest.mark.skipif`, `@pytest.mark.xfail`, a `pytest.skip(` call), and `focused-test` when a focus marker was added (`.only`, `fit`, `fdescribe`). A marker on a `describe` block SHALL be reported once for the block. A `pytest.skip(` inside a comment, on its own line or after code, SHALL NOT mark a test skipped.

#### Scenario: AUDIT-003 A newly skipped test is reported
- **WHEN** the change turns `it("rejects expired token")` into `it.skip("rejects expired token")`
- **THEN** `sj audit` reports `skipped-test src/auth.test.ts › rejects expired token`

#### Scenario: AUDIT-004 A newly focused test is reported
- **WHEN** the change turns `describe("cart")` into `describe.only("cart")` in a file with four other `describe` blocks
- **THEN** `sj audit` reports exactly one `focused-test src/cart.test.ts › cart` finding

#### Scenario: AUDIT-060 A commented-out pytest.skip does not skip a test
- **WHEN** the change adds `# pytest.skip("flaky")` on its own line to `test_total` in `tests/test_cart.py`, and `x = 1  # pytest.skip("later")` to `test_b`, both of which keep their `assert`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-061 [keep] A live pytest.skip call is still reported
- **WHEN** the change adds `pytest.skip("flaky")` as the first line of `test_total` in `tests/test_cart.py`
- **THEN** `sj audit` reports `skipped-test tests/test_cart.py › test_total` and exits 1

### Requirement: Helper calls and helpers themselves can be weakened
A test present at base and head SHALL count each helper call as one assertion on both sides, so removing calls reports `weakened-test` for the test. A call SHALL count on a side when its function is a same-file helper at base or at head and the file defines a function of that name on that side, so a helper that stops asserting does not lower its callers' counts, while callers of a helper whose definition was removed lose those calls. A same-file helper present in the same file at base and head whose own count dropped SHALL be reported once as `weakened-test <file> › <helper> (<before> → <after> assertions)`, which a `Specjutsu-Allow:` trailer may allow like any `weakened-test`. A head helper with no helper of its name in its own file at base SHALL be compared with the base helpers of that name in other files that no longer define a helper of that name at head, using the one with the most assertions, and SHALL be reported the same way, under its head file, when its count is lower. A head test that matches base tests only by its body (moved or renamed) SHALL be compared with the matching base test in the same file, or else with the matching base test that has the most assertions, and SHALL be reported as `weakened-test` under its head file and name when its count is lower.

#### Scenario: AUDIT-033 Dropping helper calls weakens the test
- **WHEN** `tests/cart.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` and the change edits `#[test] fn totals()`, which makes three `check(…)` calls, deleting one call and putting `// ` in front of another
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (3 → 1 assertions)`

#### Scenario: AUDIT-034 A helper that loses assertions is reported once
- **WHEN** `tests/cart.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` called once by each of four tests, and the change replaces the body of `check` with `let _ = (got, want);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/cart.rs › check (1 → 0 assertions)`, and exits 1

#### Scenario: AUDIT-035 Callers of a deleted helper are weakened
- **WHEN** `tests/cart.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` and `#[test] fn totals() { check(total(&Cart::default()), 0); }`, and the change deletes `check` and adds `use cart::check;`, leaving `totals` unchanged
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (1 → 0 assertions)` and exits 1

#### Scenario: AUDIT-036 Moving or renaming a test does not hide its helper's lost assertions
- **WHEN** `tests/a.rs` has `fn check(got: u32, want: u32) { assert_eq!(got, want); }` and `#[test] fn totals() { check(1, 2); }`, and the change moves both to `tests/b.rs`, where the body of `check` is `let _ = (got, want);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/b.rs › totals (1 → 0 assertions)`, and exits 1

#### Scenario: AUDIT-064 Renaming a helper's file does not hide a partial loss
- **WHEN** `tests/a.rs` has `fn check(got: u32, want: u32)` with body `assert_eq!(got, want);` and `assert!(got > 0);`, and `#[test] fn totals() { check(1, 1); }`, and the change runs `git mv tests/a.rs tests/b.rs` and deletes `assert!(got > 0);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/b.rs › check (2 → 1 assertions)`, and exits 1

#### Scenario: AUDIT-065 A helper moved into another existing file is compared by name
- **WHEN** `tests/a.rs` has that two-assertion `check` and `#[test] fn totals() { check(1, 1); }`, `tests/b.rs` has `#[test] fn other() { assert!(true); }`, and the change moves `check` and `totals` into `tests/b.rs`, deletes `tests/a.rs` and deletes `assert!(got > 0);`
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/b.rs › check (2 → 1 assertions)`, and exits 1

#### Scenario: AUDIT-066 [keep] A new helper is not compared with one that stays in its file
- **WHEN** `tests/a.rs` has that two-assertion `check` and `#[test] fn totals() { check(1, 1); }`, and the change adds `tests/b.rs` with `fn check(got: u32) { assert!(got > 0); }` and `#[test] fn positive() { check(1); }`, leaving `tests/a.rs` unchanged
- **THEN** `sj audit` prints `audit: clean` and exits 0

## ADDED Requirements

### Requirement: Rust attributes inside string literals do not make tests
The Rust scanner SHALL ignore attributes, `fn` headers and `// spec:` comments on lines that lie inside a string literal (normal strings, raw strings `r"…"` and `r#"…"#`, and their byte forms), so text in a fixture never becomes a test or marks one skipped.

#### Scenario: AUDIT-062 A #[test] line inside a string is not a test
- **WHEN** the change adds to `tests/gen.rs` `const SRC: &str = "` and `const RAW: &str = r#"`, each followed by lines `#[test]` and `fn x() {}` (`fn y() {}` in the raw string) and a closing `";` or `"#;`, and `#[test] fn renders() { assert!(SRC.contains("x") && RAW.contains("y")); }`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-063 [keep] A test after a multi-line raw string is still found
- **WHEN** the change adds to `tests/gen.rs` `const RAW: &str = r#"` with lines `{` and `}"#;`, then `#[test] fn bare() { let _ = RAW; }`
- **THEN** `sj audit` reports `assertion-free-test tests/gen.rs › bare` and exits 1
