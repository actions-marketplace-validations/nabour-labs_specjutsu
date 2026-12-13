## ADDED Requirements

### Requirement: Tests in other languages link by spec comment or test name
For a test file in a `junit` suite that no dedicated reader handles (any extension other than
Rust, JS/TS and Python), the system SHALL find tests with the suite's `test_pattern`, or the
built-in default `^\s*(?:func|fun|def|fn|function)\s+(?:\([^)]*\)\s*)?([A-Za-z_][A-Za-z0-9_]*)`
when none is set; each line it matches is a test named by its capture group. A `spec: ID`
comment written with any line-comment marker (`//`, `#`, `--`, `;`) SHALL link the next test
when only blank lines, comment lines and annotation lines (starting with `@` or `[`) lie
between them. The system SHALL also read IDs from the test's name: `AUTH-003` written as is,
or as segments such as `Test_AUTH_003_x`. A match that carries no ID SHALL NOT be reported as
a test.

#### Scenario: TRACE-030 A spec comment links a Go test
- **WHEN** a junit suite with tests `**/*_test.go` holds `pay/refund_test.go` whose line 7 is `// spec: PAY-001` and line 8 is `func TestRefund(t *testing.T) {`
- **THEN** `sj trace --json` lists test `TestRefund` at `pay/refund_test.go` line 8, suite `junit`, linked to PAY-001

#### Scenario: TRACE-031 Any comment marker introduces a spec comment
- **WHEN** a junit suite holds `spec/refund.rb` with `# spec: PAY-002` above `def test_refund` and `test/refund.lua` with `-- spec: PAY-003` above `function test_refund()`
- **THEN** `sj trace` links the Ruby test to PAY-002 and the Lua test to PAY-003

#### Scenario: TRACE-032 IDs in a configured test-name pattern
- **WHEN** a junit suite sets `test_pattern = '^\s*it\s+"([^"]+)"'` and `spec/refund_spec.rb` contains `it "PAY-004 refunds the charge" do`
- **THEN** `sj trace` links test `PAY-004 refunds the charge` to PAY-004

#### Scenario: TRACE-033 An ID in a Go test's name links it
- **WHEN** `pay/refund_test.go` in a junit suite contains `func TestPAY_005_partial(t *testing.T) {` with no spec comment
- **THEN** `sj trace` links test `TestPAY_005_partial` to PAY-005

#### Scenario: TRACE-034 Annotations between the comment and the test keep the link
- **WHEN** `src/test/kotlin/RefundTest.kt` in a junit suite has `// spec: PAY-006`, then `@Test`, then `fun refundsTwice() {`
- **THEN** `sj trace` links test `refundsTwice` to PAY-006

#### Scenario: TRACE-035 Code between the comment and the test breaks the link
- **WHEN** `pay/refund_test.go` has `// spec: PAY-007`, then `var fixture = 1`, then `func TestRefund(t *testing.T) {`
- **THEN** `sj trace` reports no test linked to PAY-007

#### Scenario: TRACE-036 Functions without an ID are not tests
- **WHEN** `pay/refund_test.go` in a junit suite contains only `func helper() int {` and `func TestRefund(t *testing.T) {`, neither with an ID
- **THEN** `sj trace --json` lists no test from that file
