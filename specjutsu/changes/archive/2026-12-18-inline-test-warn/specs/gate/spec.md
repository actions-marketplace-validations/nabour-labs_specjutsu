## ADDED Requirements

### Requirement: A test the drift check cannot replay is named
When the test-drift check would replay a scenario's test but the test is a Rust test inside a
source file, so it cannot be restored without the code around it, the gate SHALL print
`warn    test-unchecked <ID> <test> (inline in <file>, not replayed)` and SHALL NOT fail for it.

#### Scenario: GATE-169 An inline test the replay skips is named
- **WHEN** the only test of TXT-002 is `txt_002_slugifies_a_greeting`, a `#[cfg(test)]` test in `src/lib.rs` added by `test(TXT-002): red`, and a later `feat(TXT-002): green` commit changes `src/lib.rs`, and `sj gate --base main --allow-unverifiable` runs
- **THEN** it prints `warn    test-unchecked TXT-002 txt_002_slugifies_a_greeting (inline in src/lib.rs, not replayed)`
