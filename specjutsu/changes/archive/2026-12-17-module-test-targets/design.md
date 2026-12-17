## Context

`gate::split_test_target` and `run::file_target` derive the Cargo target from the file path.
`gate::is_test_file` accepts only direct children of `tests/`. `run_on_base` treats "no results
and cargo failed" as `Red::Compile`, which is valid proof.

## Goals / Non-Goals

**Goals:** Cargo's auto-discovered `tests/<target>/main.rs` layout works in `sj test <ID>` and
`sj gate`, with proof no weaker than the one-file-per-binary layout gives.

**Non-Goals:** resolving modules of a declared `[[test]]` whose files sit directly in `tests/`
(they become `unverifiable`); moving sj-cli's tests; isolating a broken sibling module during
`sj test <ID>` on head (it is reported as a build failure, as any broken file in a target is);
joining `sj test <ID>` results by module, so two same-named tests in different modules of one
target both run and the other one's result is attributed to the scenario being run. The gate
does join by module (GATE-126).

## Decisions

- **A file belongs to target `<t>` when it is under `<pkg>/tests/<t>/` and
  `<pkg>/tests/<t>/main.rs` exists.** This is Cargo's own rule. Rejected: parsing `mod`
  declarations, which needs a Rust parser for `#[path]` and `cfg` and buys nothing here.
- **A missing target is recognised from cargo's `no test target named` error** and mapped to
  `unverifiable`. Rejected: `cargo metadata` before each run, a second process for the same answer.
- **Sibling compile failures are isolated by retrying.** When a module target fails to build on
  base, each module file named by a compiler error location is emptied in the temporary base
  checkout and the target is built again. This repeats until the build succeeds. Only the files
  with an error in the first, unmodified build have their tests recorded `red:compile`. A file
  that first fails after an emptying, and a child module of an emptied file without a
  first-build error of its own, are `unverifiable`, naming the module that didn't compile. If a
  failing build names no not-yet-emptied module file of the target, the remaining tests are
  `unverifiable`. Rejected: crediting all tests `red:compile`
  (the false proof), and failing all closed (one test of a new API would block every other
  new test in the PR).
- **Base runs of a module target pass the target tests' names as libtest filters**, and results
  are joined on `<module>::…::<name>`. Without the filter every gate would run the whole suite
  on base.

## Risks / Trade-offs

- [An emptied module is used by a sibling, e.g. a shared helper module] -> the sibling then fails
  to compile, is emptied too, and is `unverifiable`: nothing shows its tests fail on the old code.
- [Each non-compiling module can cost one more incremental build] -> only on a failing base
  build, bounded by the number of module files.
