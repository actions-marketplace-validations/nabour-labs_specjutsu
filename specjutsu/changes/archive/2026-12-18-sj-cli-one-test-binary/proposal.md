## Why

Every file in `crates/sj-cli/tests/` is its own Cargo test binary: 107 binaries, each linked
and run one after another. A workspace test run spends most of its time waiting on them. One
binary runs all of sj-cli's tests in parallel threads; measured on a throwaway copy, the full
sj-cli run went from 378s and 424s to 293s and 175s (the machine was loaded), and a relink of
one changed test file from 15s to 8s. The win is mostly parallelism, not link time.

sj 0.7.0 can now gate and run tests in modules of one test binary (`tests/it/main.rs` and its
modules), so the move is safe to do.

Exempt: refactor — pure move of test code into modules of one test binary. No behaviour of sj
changes, no test is added, removed or reworded, and test names (they carry the scenario IDs)
stay the same.

## What Changes

- `crates/sj-cli/tests/*.rs` become modules of one test binary, `crates/sj-cli/tests/it/main.rs`.
- `main.rs` declares the shared `support` module once; modules reach it through `crate::support`.
- Test function names are unchanged, so `sj test <ID>` and the gate find them as before, now
  through `--test it`.
- No test is added, removed or edited apart from paths and `use` lines the move requires.

## Capabilities

### Modified Capabilities

None. A refactor of test layout only.

## Impact

- `crates/sj-cli/tests/`: 107 files moved to `crates/sj-cli/tests/it/` (git renames).
- Paths built from `CARGO_MANIFEST_DIR` are unchanged. The `include_str!` in `next_brief.rs`
  needs one more `../`.
- CI gates with the released 0.7.0 (the pin moves in the PR before this one).
