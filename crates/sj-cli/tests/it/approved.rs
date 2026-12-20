//! Fixture helper: approve an open change with `sj spec approve`, so `sj verify` (LOOP-207)
//! doesn't report it as unapproved in a test about something else.

use std::path::Path;

use assert_cmd::Command;

/// Run `sj spec approve <change>` in `root` once the change's specs are final.
pub fn approve(root: &Path, change: &str) {
    Command::cargo_bin("sj")
        .unwrap()
        .args(["spec", "approve", change])
        .arg("--root")
        .arg(root)
        .assert()
        .success();
}
