## MODIFIED Requirements

### Requirement: sj hook git pre-commit checks the staged files
`sj hook git pre-commit` SHALL make the pre-edit decision (ADAPT-006) for every path in
`git diff --cached --name-only --no-renames --diff-filter=ACMRTD`, each in the project whose
`specjutsu.toml` is its nearest ancestor in the work tree; a path under no project is not judged. In `guided` and `strict` modes, when any
file is blocked, it SHALL print `specjutsu: <path>: <reason>` on stderr for each blocked file, then
`specjutsu: to commit anyway, git commit --no-verify`, and exit 1. In `advisory` mode it SHALL
print the same lines for warned files and exit 0. Unstaged and untracked files SHALL NOT be
judged. During a merge, rebase, cherry-pick or revert (`MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD`,
`rebase-merge/` or `rebase-apply/` in the git directory) it SHALL exit 0 without judging. Any internal error SHALL
exit 0 with a warning; the installed block SHALL let the commit through with a warning when `sj`
is not on `PATH`.

#### Scenario: ADAPT-069 A staged source file before red blocks the commit
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red record, and `src/auth.rs` is staged
- **THEN** `sj hook git pre-commit` prints `specjutsu: src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)` and `specjutsu: to commit anyway, git commit --no-verify` on stderr and exits 1

#### Scenario: ADAPT-070 Only staged files are judged
- **WHEN** the same `src/auth.rs` is modified but not staged and only `tests/auth.rs` is staged
- **THEN** `sj hook git pre-commit` exits 0

#### Scenario: ADAPT-078 A project in a subfolder is judged
- **WHEN** `specjutsu.toml` is in `pkg/` with mode `guided`, the active task names AUTH-005 with no red record, and `pkg/src/auth.rs` is staged
- **THEN** `sj hook git pre-commit`, run from the top of the work tree, prints `specjutsu: pkg/src/auth.rs: write a failing test for AUTH-005 first (sj test AUTH-005)` and exits 1

#### Scenario: ADAPT-071 Advisory mode warns and lets the commit through
- **WHEN** mode is `advisory` and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** it prints the same `specjutsu: src/auth.rs: …` line and exits 0

#### Scenario: ADAPT-072 A merge in progress is not judged
- **WHEN** `.git/MERGE_HEAD` exists and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** `sj hook git pre-commit` exits 0 and prints nothing

#### Scenario: ADAPT-073 A broken setup never blocks a commit
- **WHEN** `specjutsu.toml` is not valid TOML and `src/auth.rs` is staged, and separately `git commit` runs the installed hook with no `sj` on `PATH`
- **THEN** both let the commit through, each printing a warning

#### Scenario: ADAPT-120 A revert in progress is not judged
- **WHEN** `REVERT_HEAD` exists in the git directory and `src/auth.rs` is staged with AUTH-005 unproven
- **THEN** `sj hook git pre-commit` exits 0 and prints nothing
