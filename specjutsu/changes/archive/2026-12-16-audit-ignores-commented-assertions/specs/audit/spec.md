## ADDED Requirements

### Requirement: Assertions in comments do not count
The audit SHALL leave out comments when it counts a test's or helper's assertions, its calls to configured assertion helpers and its calls to same-file helpers, on both sides of the change: Rust and JS/TS line and block comments, and Python `#` comments, on their own line or after code. A comment marker inside a string literal SHALL NOT start a comment. A commented-out `#[should_panic]` SHALL NOT count. A change to an assertion in a comment SHALL NOT be reported as `rewritten-expectation`.

#### Scenario: AUDIT-046 Commenting out an assertion weakens a Rust or TypeScript test
- **WHEN** the change turns the only assertion of `totals` in `tests/cart.rs` into `// assert_eq!(total(), 5);` and the only one of `adds` in `cart.test.ts` into `// expect(add(2, 3)).toBe(5);`
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (1 → 0 assertions)` and `weakened-test cart.test.ts › adds (1 → 0 assertions)`, and exits 1

#### Scenario: AUDIT-047 Trailing and block comments do not count
- **WHEN** the change turns the only assertion of `trailing` in `tests/cart.rs` into `run(); // assert_eq!(total(), 5);`, that of `nested` into `/* a /* b */ assert_eq!(total(), 5); */`, and that of `block` in `cart.test.ts` into a `/* … */` comment over three lines with `expect(add(2, 3)).toBe(5);` on the second
- **THEN** `sj audit` reports `weakened-test` with `(1 → 0 assertions)` for `trailing`, `nested` and `block`

#### Scenario: AUDIT-048 Commented-out Python checks do not count
- **WHEN** the change turns the only check of `test_rejects` in `tests/test_cart.py` into `# with pytest.raises(ValueError):` and that of `test_total` into `pass  # self.assertEqual(total(), 5)`
- **THEN** `sj audit` reports `weakened-test` with `(1 → 0 assertions)` for both tests

#### Scenario: AUDIT-049 A comment marker inside a string hides nothing
- **WHEN** the change adds to `tests/urls.rs` the test `links` with `let u = "http://x"; assert_eq!(u, link());` on one line and the test `unchecked` with `let u = "http://x"; // assert_eq!(u, link());`, and the same pair with `"#1"` to `tests/test_tags.py` as `test_tag` (`tag = "#1"; self.assertEqual(tag, first())`) and `test_unchecked` (`tag = "#1"  # self.assertEqual(tag, first())`)
- **THEN** `sj audit` reports `assertion-free-test` for `unchecked` and `test_unchecked`, and nothing for `links` or `test_tag`

#### Scenario: AUDIT-050 A helper call or helper assertion in a comment does not count
- **WHEN** `tests/cart.rs` defines `fn check(got: u32) { assert_eq!(got, 5); }` and the change turns the only `check(total());` of `totals` into `run(); // check(total());`, and, in a second repository with the same files, the change turns the body of `check` into `// assert_eq!(got, 5);`
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › totals (1 → 0 assertions)` in the first repository and `weakened-test tests/cart.rs › check (1 → 0 assertions)` in the second

#### Scenario: AUDIT-051 A commented-out should_panic does not count
- **WHEN** the change turns `#[should_panic]` above the test `rejects` in `tests/cart.rs`, its only check, into `// #[should_panic]`
- **THEN** `sj audit` reports `weakened-test tests/cart.rs › rejects (1 → 0 assertions)`

#### Scenario: AUDIT-052 Editing a commented-out assertion is not a rewritten expectation
- **WHEN** the change edits `src/lib.rs` and, in the test `totals`, changes `// assert_eq!(total(), 4);` to `// assert_eq!(total(), 5);` and leaves its live assertion as it was
- **THEN** `sj audit` prints `audit: clean` and exits 0
