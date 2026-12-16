## MODIFIED Requirements

### Requirement: Rust attributes inside string literals do not make tests
The Rust scanner SHALL ignore attributes, `fn` headers and `// spec:` comments on lines that lie inside a string literal (normal strings, raw strings `r"…"` and `r#"…"#`, and their byte forms) or inside a `/* … */` block comment, so text in a fixture or a commented-out block never becomes a test or marks one skipped. A `fn` item inside a string literal or a comment SHALL NOT be a same-file helper.

#### Scenario: AUDIT-062 A #[test] line inside a string is not a test
- **WHEN** the change adds to `tests/gen.rs` `const SRC: &str = "` and `const RAW: &str = r#"`, each followed by lines `#[test]` and `fn x() {}` (`fn y() {}` in the raw string) and a closing `";` or `"#;`, and `#[test] fn renders() { assert!(SRC.contains("x") && RAW.contains("y")); }`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-063 A test after a multi-line raw string is still found
- **WHEN** the change adds to `tests/gen.rs` `const RAW: &str = r#"` with lines `{` and `}"#;`, then `#[test] fn bare() { let _ = RAW; }`
- **THEN** `sj audit` reports `assertion-free-test tests/gen.rs › bare` and exits 1

#### Scenario: AUDIT-067 A #[test] inside a block comment is not a test
- **WHEN** `tests/cart.rs` has `#[test] fn totals()` asserting `assert_eq!(1, 1);`, and the change adds above it the lines `/*`, `#[test]`, `fn old() {}` and `*/`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-068 An #[ignore] that ends a block comment does not skip the test below
- **WHEN** `tests/cart.rs` has `#[test] fn totals()` asserting `assert_eq!(1, 1);`, and the change adds directly above `#[test]` the lines `/* disabled while flaky:` and `#[ignore] */`
- **THEN** `sj audit` prints `audit: clean` and exits 0

#### Scenario: AUDIT-070 [keep] A test below a block comment is still found
- **WHEN** the change adds to `tests/cart.rs` the lines `/* checks the empty cart */`, `#[test]` and `fn bare() { let _ = 1; }`
- **THEN** `sj audit` reports `assertion-free-test tests/cart.rs › bare` and exits 1

#### Scenario: AUDIT-069 A fn inside a string is not a same-file helper
- **WHEN** the change adds to `tests/gen.rs` `const SRC: &str = "`, `fn check(x: u32) { assert!(x > 0); }` and `";` on three lines, then `fn check(x: u32) -> u32 { x }` and `#[test] fn uses() { check(1); }`
- **THEN** `sj audit` reports `assertion-free-test tests/gen.rs › uses` and exits 1
