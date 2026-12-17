# Tasks

## 1. sj test
Files: crates/sj-core/src/run/**, crates/sj-cli/tests/test_module_targets.rs
- [x] 1.1 Map a module file to its test target (RUN-058)

## 2. sj gate
Files: crates/sj-core/src/gate.rs, crates/sj-runners/src/cargo.rs, crates/sj-cli/tests/gate_module_targets.rs
- [x] 2.1 Run module tests on base with their target, filtered and joined by module (GATE-124..127)
- [x] 2.2 A missing target on base is unverifiable (GATE-128)
- [x] 2.3 Credit a compile failure only to the modules that fail (GATE-129, GATE-130)
- [x] 2.4 Resolve module targets as sj test does, and credit nothing when the binary crashes on base (GATE-131..133)

## 3. Docs
Files: README.md, site/manual.html, CHANGELOG.md
- [x] 3.1 Document module test targets for sj test and sj gate, with a changelog entry (no-scenario: docs)
