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

### Requirement: sj hook git commit-msg judges a commit by the scenarios its message names
`sj hook git commit-msg <file>` SHALL read the subject, the first line of `<file>` that is neither
blank nor a `#` comment, less any leading `fixup! `, `squash! ` or `amend! `. When the subject
starts with `feat(<scope>)` or `fix(<scope>)`, an optional `!` and `:`, and `<scope>` is a
comma-separated list of scenario IDs or ranges whose prefixes are each used by a scenario in the
project's specs or open changes, every staged source file SHALL be judged by those IDs in place of
the active task's: each ID needs a red run, with the exemptions of the pre-edit decision, and an
ID that no scenario has SHALL be refused as `no scenario <ID>`. Any other subject SHALL get the
decision `sj hook git pre-commit` makes. Modes, project lookup, output lines, exit codes, the
merge, rebase, cherry-pick and revert skip and the handling of internal errors SHALL be those of
`sj hook git pre-commit`.

#### Scenario: ADAPT-089 A named scenario with no red run is refused
- **WHEN** mode is `guided`, the active task names AUTH-005 which has a red run, AUTH-006 has none, `src/auth.rs` is staged and the message is `feat(AUTH-006): green`
- **THEN** it prints `specjutsu: src/auth.rs: write a failing test for AUTH-006 first (sj test AUTH-006)` and `specjutsu: to commit anyway, git commit --no-verify` on stderr and exits 1

#### Scenario: ADAPT-090 A later task's commit passes on its own red run
- **WHEN** mode is `guided`, the active task names AUTH-005 which has no red run, AUTH-006 has one, `src/auth.rs` is staged and the message is `feat(AUTH-006): green`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-091 A fix is judged like a feat
- **WHEN** the state is that of ADAPT-089 and the message is `fix(AUTH-006): refresh twice`
- **THEN** it exits 1 naming AUTH-006

#### Scenario: ADAPT-092 Every scenario in a range or list is needed
- **WHEN** AUTH-005 and AUTH-007 have red runs, AUTH-006 has none, `src/auth.rs` is staged and the message is `feat(AUTH-005..007): green`
- **THEN** it exits 1 naming AUTH-006 and neither AUTH-005 nor AUTH-007, and `feat(AUTH-005, AUTH-007): green` exits 0

#### Scenario: ADAPT-093 A scope that is not scenario IDs gets the active-task check
- **WHEN** mode is `guided`, the active task names AUTH-005 with no red run and `src/auth.rs` is staged
- **THEN** each of `feat(cli): flag`, `fix(UTF-8): decode` and `chore: tidy` exits 1 naming AUTH-005

#### Scenario: ADAPT-094 An ID no scenario has is refused
- **WHEN** mode is `guided`, the prefix AUTH is in use, no scenario is AUTH-999, `src/auth.rs` is staged and the message is `feat(AUTH-999): green`
- **THEN** it prints `specjutsu: src/auth.rs: no scenario AUTH-999` on stderr and exits 1

#### Scenario: ADAPT-095 A commit with no staged source file passes
- **WHEN** AUTH-006 has no red run, only `README.md` is staged and the message is `feat(AUTH-006): document refresh`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-096 A keep scenario needs no red run
- **WHEN** AUTH-006 is marked `[keep]` and has no red run, `src/auth.rs` is staged and the message is `feat(AUTH-006): move`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-097 A clean merge is not refused
- **WHEN** the block is installed, mode is `guided`, the active task names AUTH-005 with no red run, and `git merge --no-ff` merges a branch that changes `src/auth.rs` without conflicts
- **THEN** `.git/hooks/commit-msg` holds the block and the merge commit is created

#### Scenario: ADAPT-098 The subject is read past comments and autosquash prefixes
- **WHEN** the state is that of ADAPT-090 and the message file holds `# comment`, a blank line, then `fixup! feat(AUTH-006): green`
- **THEN** it exits 0 and prints nothing

#### Scenario: ADAPT-099 Advisory mode warns and lets the commit through
- **WHEN** the state is that of ADAPT-089 with mode `advisory`
- **THEN** it prints the AUTH-006 line and exits 0

#### Scenario: ADAPT-100 An unreadable message file never blocks
- **WHEN** `sj hook git commit-msg missing.txt` runs and `missing.txt` does not exist
- **THEN** it prints a `specjutsu: hook error:` line naming `missing.txt` and exits 0
