## ADDED Requirements

### Requirement: Tests in other languages link by spec comment or test name
For a test file in a `junit` suite that no dedicated reader handles (any extension other than
Rust, JS/TS and Python), the system SHALL find tests with the suite's `test_pattern`, or the
built-in default `^\s*(?:(?:@[\w.:]+(?:\([^)]*\))?|\[[^\]]*\])\s*)*(?:func|fun|def|fn|function)\s+(?:\([^)]*\)\s*)?([A-Za-z_][A-Za-z0-9_]*)`
when none is set; each line it matches is a test named by its capture group, also when the line
starts with an annotation. A `spec: ID`
comment written with any line-comment marker (`//`, `#`, `--`, `;`) SHALL link the next test
when only blank lines, comment lines and annotation lines lie between them. An annotation line
SHALL hold nothing but annotations and an optional trailing comment (line or `/* */`), where an annotation
is `@name` with optional arguments in balanced parentheses, also after a space, `[...]` or `#[...]`, and brackets
inside quotes don't count; a line with an annotation followed by other code breaks the link
unless the pattern matches it. A line starting with `#[` is not a comment line; a line holding only a
`/* */` comment is one. The system SHALL also read IDs from the test's name: `AUTH-003` written as is,
or a run of capital letters closing a name segment followed by a number segment, so
`Test_AUTH_003_x` and `TestAUTH_003_x` give AUTH-003; lowercase segments such as
`test_refund_2` give no ID. A match that carries no ID SHALL NOT be reported as a test. A
test's body SHALL run from its matched line to the line before the next declaration, or to
the end of the file, leaving out blank, comment and annotation lines at its
end. A declaration is a line, other than a comment line, that the suite's pattern matches,
that the default pattern matches, or that the default pattern matches once leading modifiers
(`public`, `private`, `protected`, `internal`, `static`, `final`, `open`, `override`,
`suspend`, `async`, `inline`, `export`, `local`) are dropped; only lines the suite's pattern matches
can be tests.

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

#### Scenario: TRACE-037 A generic test's body runs until the next declaration
- **WHEN** the change adds `pay/refund_test.go` to a junit suite with, in order, the lines `// spec: PAY-001`, `func TestRefund(t *testing.T) {`, `got := refund(5)`, `assert.Equal(t, 5, got)`, `}`, a blank line, `// spec: PAY-002`, `func TestVoid(t *testing.T) {`, `void(5)` and `}`
- **THEN** `sj audit` reports `assertion-free-test pay/refund_test.go › TestVoid` and no finding for `TestRefund`

#### Scenario: TRACE-038 Lowercase name segments carry no ID
- **WHEN** `spec/refund.rb` in a junit suite contains `def test_refund_2` and `def helper_v_2`, with no spec comment
- **THEN** `sj trace --json` lists no test from that file, and `sj audit` on a change adding the file reports no finding for it

#### Scenario: TRACE-039 An annotation on the declaration line keeps the link
- **WHEN** `src/test/kotlin/RefundTest.kt` in a junit suite has `// spec: PAY-001`, then `@Test fun refundsFive() { refund(5) }`, then `fun other() { refund(6) }`
- **THEN** `sj trace` links test `refundsFive` to PAY-001 and links no test named `other`

#### Scenario: TRACE-040 An annotated declaration the pattern misses breaks the link
- **WHEN** Kotlin files in a junit suite each have `// spec: PAY-001`, then one of ``@Test fun `refunds five`() { refund(5) }``, `@Test private fun refundsFive() { refund(5) }` or `#[Test] public function refundsFive() { refund(5); }`, then `fun other() {`
- **THEN** `sj trace` links no test to PAY-001

#### Scenario: TRACE-041 Brackets inside annotation arguments keep the link
- **WHEN** `src/test/kotlin/RefundTest.kt` in a junit suite has `// spec: PAY-001`, then `@DisplayName("refund :) (five)") @Tag(name(1)) // slow`, then `#[Group("a]")]`, then `fun refundsFive() {`
- **THEN** `sj trace` links test `refundsFive` to PAY-001
