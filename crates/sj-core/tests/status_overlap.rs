//! The prefix rule behind `sj status --worktrees` overlap lines
//! (specjutsu/changes/status-across-worktrees): two globs overlap when the part of one
//! before its first `*`, `?` or `[` is a prefix of the other's, or the reverse.

use sj_core::agent_loop::status::globs_overlap;

// spec: LOOP-183
#[test]
fn loop_183_globs_overlap_by_their_literal_prefix() {
    // The scenario's pairs.
    assert!(globs_overlap(
        "crates/sj-core/src/gain.rs",
        "crates/sj-core/src/**"
    ));
    assert!(globs_overlap(
        "crates/sj-core/src/**",
        "crates/sj-core/src/gain.rs"
    ));
    assert!(!globs_overlap("README.md", "crates/sj-core/src/**"));
    assert!(!globs_overlap("crates/sj-core/src/gain.rs", "site/**"));
    assert!(!globs_overlap("crates/sj-core/src/**", "site/**"));
    assert!(!globs_overlap("README.md", "site/**"));

    // Neither literal prefix (`src/a`, `src/b.rs`) starts the other.
    assert!(!globs_overlap("src/a*.rs", "src/b.rs"));
    // `?` and `[` end the literal prefix too.
    assert!(globs_overlap("src/a?.rs", "src/ab.rs"));
    assert!(globs_overlap("src/[ab].rs", "src/c.rs"));
}
