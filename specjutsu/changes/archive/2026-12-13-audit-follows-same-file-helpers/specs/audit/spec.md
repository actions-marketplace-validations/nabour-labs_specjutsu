## MODIFIED Requirements

### Requirement: Tests that lose or lack assertions are reported
The audit SHALL count assertions in each test body: Rust `assert*!`, `debug_assert*!`, `prop_assert*!` (proptest) and `panic!` macros, `#[should_panic]` and `.assert()` method calls (assert_cmd's entry point); JS/TS `expect(` and `assert` calls; Python `assert` statements, `pytest.raises` and `self.assert*` calls. A test present at base and head whose count dropped SHALL be reported as `weakened-test <file> › <name> (<before> → <after> assertions)`. A test added at head with a count of zero SHALL be reported as `assertion-free-test`. A helper named in the config's `[audit] assert_helpers` list, and a call to a same-file assertion helper, SHALL each count as an assertion.

#### Scenario: AUDIT-005 Removing assertions weakens a test
- **WHEN** the change edits `test_total_with_discount` from five `assert` statements to two
- **THEN** `sj audit` reports `weakened-test tests/test_cart.py › test_total_with_discount (5 → 2 assertions)`

#### Scenario: AUDIT-006 A new test without assertions is reported
- **WHEN** the change adds `#[test] fn computes_total() { let _ = total(&cart); }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › computes_total`

#### Scenario: AUDIT-007 A configured assertion helper counts
- **WHEN** `specjutsu.toml` has `[audit] assert_helpers = ["assert_snapshot"]` and a new test's only check is `assert_snapshot(out)`
- **THEN** `sj audit` reports no `assertion-free-test` for it

#### Scenario: AUDIT-014 An assert_cmd chain counts as an assertion
- **WHEN** the change adds `#[test] fn runs() { Command::cargo_bin("x").unwrap().assert().success(); }` to `tests/cli.rs`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-027 A proptest assertion counts as an assertion
- **WHEN** the change adds a `proptest!` test to `tests/props.rs` whose body asserts only with `prop_assert!(x > 0)`, and another that uses only `prop_assert_eq!(a, b)` and `prop_assert_ne!(a, c)`, and a third test with no assertion
- **THEN** `sj audit` reports `assertion-free-test` for the third test only

## ADDED Requirements

### Requirement: Calls to same-file assertion helpers count as assertions
A same-file helper SHALL be a function defined in the same file as the test, that is not itself a test, and whose text after its own name holds an assertion the audit counts or a call to another same-file helper; helpers SHALL be found transitively, and a helper that calls itself or sits in a cycle SHALL be a helper only if some function in the cycle asserts. Rust helpers are `fn` items; Python helpers are `def`s at any depth, called by name or as `self.<name>(`; JS/TS helpers are `function <name>(` declarations, with or without type parameters, and `const`, `let` or `var` bindings to an arrow or `function` expression. Each call to a helper in a test or helper body SHALL count as one assertion; a call on a comment line, and the declaration of a function with that name, SHALL NOT. A Rust call written `<Type>::<name>(`, where the type's name starts with an uppercase letter, SHALL count only when the type is `Self` or the file has an `impl` block for it. Helpers in other files SHALL NOT be followed. The `assertion-free-test` fix line SHALL read `assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers``.

#### Scenario: AUDIT-030 A Rust test that asserts through a same-file helper is not assertion-free
- **WHEN** the change adds to `tests/cart.rs` `fn check(got: u32, want: u32) { assert_eq!(got, want); }`, `fn setup() -> Cart { Cart::default() }`, `#[test] fn totals() { check(total(&setup()), 0); }` and `#[test] fn builds() { let _ = setup(); }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › builds` and no finding for `totals`

#### Scenario: AUDIT-031 Helpers are followed through other helpers but not into other files
- **WHEN** the change adds to `tests/cart.rs` `fn check(got: u32, want: u32) { assert_eq!(got, want); }`, `fn check_all(xs: &[u32]) { for x in xs { check(*x, 1); } }` and `#[test] fn ones() { check_all(&[1, 1]); }`, and adds `#[test] fn shared() { common::check_cart(&cart()); }` to `tests/orders.rs`, where `check_cart` is defined in `tests/common/mod.rs`
- **THEN** `sj audit` reports `assertion-free-test tests/orders.rs › shared` with the line `        fix: assert the behaviour the test exercises; for an assertion helper in another file, list it in `[audit] assert_helpers`` under it, and no finding for `ones`

#### Scenario: AUDIT-032 Python and JS/TS tests that assert through same-file helpers are not assertion-free
- **WHEN** the change adds to `tests/test_cart.py` `def check(got, want):` with body `assert got == want` and `def test_total():` with body `check(total([]), 0)`, and adds to `src/cart.test.ts` `const check = (got: number, want: number) => { expect(got).toBe(want) }` and `it("totals", () => { check(total([]), 0) })`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-037 A constructor that asserts does not make other types' constructors count
- **WHEN** the change adds to `tests/cart.rs` `struct Fx;`, `impl Fx { fn new() -> Self { assert!(ready()); Fx } }`, `#[test] fn lists() { let v: Vec<u32> = Vec::new(); let _ = v; }` and `#[test] fn fixture() { let _ = Fx::new(); }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › lists` and no finding for `fixture`

### Requirement: Helper calls and helpers themselves can be weakened
A test present at base and head SHALL count each helper call as one assertion on both sides, so removing calls reports `weakened-test` for the test. A call SHALL count on a side when its function is a same-file helper at base or at head and the file defines a function of that name on that side, so a helper that stops asserting does not lower its callers' counts, while callers of a helper whose definition was removed lose those calls. A same-file helper present in the same file at base and head whose own count dropped SHALL be reported once as `weakened-test <file> › <helper> (<before> → <after> assertions)`, which a `Specjutsu-Allow:` trailer may allow like any `weakened-test`. A head test that matches base tests only by its body (moved or renamed) SHALL be compared with the matching base test in the same file, or else with the matching base test that has the most assertions, and SHALL be reported as `weakened-test` under its head file and name when its count is lower.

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
