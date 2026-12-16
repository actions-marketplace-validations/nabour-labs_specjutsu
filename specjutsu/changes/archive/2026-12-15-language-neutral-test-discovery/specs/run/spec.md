## ADDED Requirements

### Requirement: A test found by the generic reader joins its JUnit case
When a `junit` suite's report names a case after a test the generic reader found, the system
SHALL record that case's result for the test, matching the case name against the test name
when the report gives no file.

#### Scenario: RUN-026 A Go test's result is read from its report
- **WHEN** `sj test PAY-001` runs a junit suite whose command writes a report with a passing case named `TestRefund` (classname `example.com/pay`, no file attribute), and `pay/refund_test.go` has `// spec: PAY-001` above `func TestRefund(t *testing.T) {`
- **THEN** the run records PAY-001 as passed by test `pay/refund_test.go::TestRefund`
