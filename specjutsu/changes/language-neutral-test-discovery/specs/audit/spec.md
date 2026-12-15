## MODIFIED Requirements

### Requirement: Tests that lose or lack assertions are reported
The audit SHALL count assertions in each test body: Rust `assert*!`, `debug_assert*!`, `prop_assert*!` (proptest) and `panic!` macros, `#[should_panic]` and `.assert()` method calls (assert_cmd's entry point); JS/TS `expect(` and `assert` calls; Python `assert` statements, `pytest.raises` and `self.assert*` calls; in any other language, `expect`, `assert*` and `should*` words and Go's `t.Error`, `t.Errorf`, `t.Fatal`, `t.Fatalf`, `t.Fail` and `t.FailNow` calls, leaving out the test's own name and comment lines (`//`, `#`, `--` and `;`, but not `#` in Swift, where it starts a macro such as `#expect`, nor `#[` in any language, where it starts an attribute). A test present at base and head whose count dropped SHALL be reported as `weakened-test <file> › <name> (<before> → <after> assertions)`. A test added at head with a count of zero SHALL be reported as `assertion-free-test`. A helper named in the config's `[audit] assert_helpers` list, and a call to a same-file assertion helper, SHALL each count as an assertion.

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

#### Scenario: AUDIT-028 Go testing failures count as assertions
- **WHEN** the change adds to `pay/refund_test.go` in a junit suite `// spec: PAY-001` above `func TestRefund(t *testing.T) {` whose body's only check is `if got := refund(5); got != 5 { t.Errorf("got %d", got) }`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-029 Ruby and Kotlin assertions count
- **WHEN** the change adds a Ruby test whose only check is `assert_equal 5, refund(5)` and a Kotlin test whose only check is `assertEquals(5, refund(5))`, each in a junit suite with a spec comment
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-038 A test's own name and comments are not assertions
- **WHEN** the change adds, each in a junit suite with a spec comment, a Kotlin test `@Test fun shouldRefundFive() { refund(5) }` and a Go test `func TestRefund(t *testing.T) {` whose body is only `refund(5)` and `// TODO: assert the result`
- **THEN** `sj audit` reports `assertion-free-test` for both tests

#### Scenario: AUDIT-040 A test's own name is not a rewritten expectation
- **WHEN** a one-line Kotlin test `@Test fun shouldRefund() { refund(5) }` in a junit suite with a spec comment changes to `refund(6)` in the same change as a source file
- **THEN** `sj audit` reports no `rewritten-expectation` for `shouldRefund`

#### Scenario: AUDIT-039 A Swift #expect counts as an assertion
- **WHEN** the change adds to `Tests/RefundTests.swift` in a junit suite `// spec: PAY-001` above `func refundsFive() {` whose body's only check is `#expect(refund(5) == 5)`
- **THEN** `sj audit` prints `audit: clean` and exits 0
