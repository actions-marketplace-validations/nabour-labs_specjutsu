## MODIFIED Requirements

### Requirement: Helper calls and helpers themselves can be weakened
A test present at base and head SHALL count each helper call as one assertion on both sides, so removing calls reports `weakened-test` for the test. A call SHALL count on a side when its function is a same-file helper at base or at head and the file defines a function of that name on that side, so a helper that stops asserting does not lower its callers' counts, while callers of a helper whose definition was removed lose those calls. A same-file helper present in the same file at base and head whose own count dropped SHALL be reported once as `weakened-test <file> › <helper> (<before> → <after> assertions)`, which a `Specjutsu-Allow:` trailer may allow like any `weakened-test`. A head helper with no helper of its name in its own file at base, in a file git reports as renamed from a base file that has a helper of that name, SHALL be compared with that helper alone and reported the same way, under its head file, when its count is lower. Any other head helper with no helper of its name in its own file at base SHALL be compared with the base helpers of that name in other files that no longer define a helper of that name at head, using the one with the most assertions, and SHALL be reported the same way, under its head file, when its count is lower. A head test that matches base tests only by its body (moved or renamed) SHALL be compared with the matching base test in the same file, or else with the matching base test that has the most assertions, and SHALL be reported as `weakened-test` under its head file and name when its count is lower.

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

#### Scenario: AUDIT-066 A new helper is not compared with one that stays in its file
- **WHEN** `tests/a.rs` has that two-assertion `check` and `#[test] fn totals() { check(1, 1); }`, and the change adds `tests/b.rs` with `fn check(got: u32) { assert!(got > 0); }` and `#[test] fn positive() { check(1); }`, leaving `tests/a.rs` unchanged
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-081 Renaming several files does not compare their same-named helpers with each other
- **WHEN** `tests/a.rs` has `fn answer(x: u32) { assert!(x > 0); assert!(x < 9); }` and `#[test] fn one() { answer(1); }`, `tests/b.rs` has `fn answer(x: u32) { assert!(x > 0); }` and `#[test] fn two() { answer(1); }`, and the change runs `git mv tests/a.rs tests/it/a.rs` and `git mv tests/b.rs tests/it/b.rs`, editing neither
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-082 A renamed file's helper is still compared with its own base helper
- **WHEN** `tests/a.rs` has `fn answer(x: u32) { assert!(x > 0); assert!(x < 9); }` and `#[test] fn one() { answer(1); }`, `tests/b.rs` has `fn answer(x: u32) { assert!(x > 0); assert!(x < 9); assert!(x != 5); }` and `#[test] fn two() { answer(1); }`, and the change runs `git mv tests/a.rs tests/it/a.rs` and `git mv tests/b.rs tests/it/b.rs` and deletes `assert!(x != 5);` from `answer` in `tests/it/b.rs` only
- **THEN** `sj audit` reports exactly one finding, `weakened-test tests/it/b.rs › answer (3 → 2 assertions)`, and exits 1
