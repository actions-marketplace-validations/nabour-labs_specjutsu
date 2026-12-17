## ADDED Requirements

### Requirement: sj hook git commit-msg judges a commit by the scenarios its message names
`sj hook git commit-msg <file>` SHALL read the subject, the first line of `<file>` that is neither
blank nor a `#` comment, less any leading `fixup! `, `squash! ` or `amend! `. When the subject
starts with `feat(<scope>)` or `fix(<scope>)`, an optional `!` and `:`, and `<scope>` is a
comma-separated list of scenario IDs or ranges whose prefixes are each used by a scenario in the
project's specs or open changes, every staged source file SHALL be judged by those IDs in place of
the active task's: each ID needs a red run, with the exemptions of the pre-edit decision, and an
ID that no scenario has SHALL be refused as `no scenario <ID>`. Any other subject SHALL get the
decision `sj hook git pre-commit` makes. Modes, project lookup, output lines, exit codes, the
merge, rebase and cherry-pick skip and the handling of internal errors SHALL be those of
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

## MODIFIED Requirements

### Requirement: sj init --agents git installs an opt-in git pre-commit hook
`sj init --agents git` SHALL add a block marked `# specjutsu:begin` / `# specjutsu:end` that runs
`sj hook git commit-msg "$1"` to the `commit-msg` file in the hooks folder of the repository's common
git directory, so linked worktrees share it. A missing file SHALL be created with a `#!/bin/sh`
line and made executable; an existing file SHALL keep every byte, with the block appended.
When `pre-commit` holds a marked block, `sj init --agents git` and `sj update` SHALL remove it as
`--remove-agents` does, but only once the block is in `commit-msg`.
The block SHALL NOT move, and both files SHALL be left as they are with a line saying why, when
`commit-msg` is not executable on Unix or is the same file as `pre-commit`. A `commit-msg` that is
not UTF-8 text is one that could not run an appended block, and `--remove-agents` SHALL leave it as
it is and still remove the block from `pre-commit`.
`sj init --remove-agents git` SHALL remove the block from `commit-msg` and from `pre-commit`, byte
for byte, and delete a file left with only the shebang. When `core.hooksPath` is set, init SHALL
write nothing for `git`, SHALL print
`git: core.hooksPath is <path>; add 'sj hook git commit-msg "$1"' to its commit-msg hook`, and SHALL
still exit 0. When an existing `commit-msg` could not run an appended `sh` block (its first line
names an interpreter other than `sh`, `bash`, `dash`, `ksh` or `zsh`, or a line before the block
starts with the `exec` or `exit` command at its first column), init SHALL write nothing for `git`, SHALL print
`git: <path> would not run an appended block; add 'sj hook git commit-msg "$1"' to it`, and SHALL
still exit 0. An existing file's mode SHALL be kept. Outside a git repository, init SHALL skip
`git`, print `git: not a git repository; skipped`, install the other agents named and exit 0; `sj init --remove-agents git` there SHALL remove
nothing and exit 0. A failure to run `git` at all SHALL still be an error.
`--agents auto` SHALL NOT install `git`.

#### Scenario: ADAPT-065 Init creates an executable commit-msg with the block
- **WHEN** the repository has no `.git/hooks/commit-msg` and `sj init --agents git` runs
- **THEN** `.git/hooks/commit-msg` starts with `#!/bin/sh`, holds the marked block running `sj hook git commit-msg "$1"`, and is executable on Unix

#### Scenario: ADAPT-066 An existing commit-msg is kept and restored on removal
- **WHEN** `.git/hooks/commit-msg` holds `#!/bin/sh` and `npm run commitlint`, then `sj init --agents git` and `sj init --remove-agents git` run
- **THEN** after init the block follows `npm run commitlint`, and after removal the file is byte for byte what it was

#### Scenario: ADAPT-067 A hooks path set by another tool is left alone
- **WHEN** `git config core.hooksPath .husky` is set and `sj init --agents git` runs
- **THEN** no file under `.husky` or `.git/hooks` changes, it prints `git: core.hooksPath is .husky; add 'sj hook git commit-msg "$1"' to its commit-msg hook`, and it exits 0

#### Scenario: ADAPT-068 [keep] Auto never installs the git hook
- **WHEN** the repository has `.claude/` and `sj init --agents auto` runs
- **THEN** neither `.git/hooks/commit-msg` nor `.git/hooks/pre-commit` is created

#### Scenario: ADAPT-075 A hook that would not run the block is left alone
- **WHEN** `.git/hooks/commit-msg` starts with `#!/usr/bin/env python3`, or holds `#!/bin/sh` and `exec npx commitlint`, and `sj init --agents git` runs
- **THEN** the file is unchanged, it prints `git: .git/hooks/commit-msg would not run an appended block; add 'sj hook git commit-msg "$1"' to it`, and it exits 0

#### Scenario: ADAPT-076 An existing hook keeps its mode
- **WHEN** `.git/hooks/commit-msg` holds `#!/bin/sh` and `npm run commitlint` with mode 0644, then `sj init --agents git` and `sj init --remove-agents git` run
- **THEN** the file's mode is 0644 after each

#### Scenario: ADAPT-077 Outside a git repository git is skipped
- **WHEN** a folder that is not in a git repository has `.claude/` and `sj init --agents claude,git` runs
- **THEN** the claude adapter is installed, it prints `git: not a git repository; skipped`, and it exits 0; a following `sj init --remove-agents git` prints `no adapter files to remove` and exits 0

#### Scenario: ADAPT-079 A git that cannot run is an error
- **WHEN** the repository has the block installed and `git` is not on `PATH`, and `sj init --agents git` and `sj init --remove-agents git` run
- **THEN** each exits 2 with `cannot run git` on stderr, and `.git/hooks/commit-msg` is unchanged

#### Scenario: ADAPT-101 Update moves an installed pre-commit block
- **WHEN** `.git/hooks/pre-commit` holds `#!/bin/sh`, `npm run lint` and the old marked block, and `sj update` runs
- **THEN** `.git/hooks/pre-commit` holds `#!/bin/sh` and `npm run lint` with no block, and `.git/hooks/commit-msg` holds the block

#### Scenario: ADAPT-102 A block that cannot move stays
- **WHEN** `.git/hooks/pre-commit` holds the old marked block, `.git/hooks/commit-msg` starts with `#!/usr/bin/env python3`, and `sj update` runs
- **THEN** both files are unchanged and it prints the `would not run an appended block` line for `commit-msg`

#### Scenario: ADAPT-103 A block does not move into a hook git would not run
- **WHEN** `.git/hooks/pre-commit` holds the old marked block, `.git/hooks/commit-msg` holds `#!/bin/sh` with mode 0644, and `sj update` runs on Unix
- **THEN** both files and their modes are unchanged, it prints `git: .git/hooks/commit-msg is not executable; make it executable and run sj update`, and it exits 0

#### Scenario: ADAPT-104 A block does not move into its own file
- **WHEN** `.git/hooks/commit-msg` is a symlink to `pre-commit`, which holds the old marked block, and `sj update` runs on Unix
- **THEN** the symlink and `pre-commit` are unchanged, it prints `git: .git/hooks/commit-msg and .git/hooks/pre-commit are the same file; give commit-msg its own file and run sj update`, and it exits 0

#### Scenario: ADAPT-105 A commit-msg that is not text is left alone
- **WHEN** `.git/hooks/commit-msg` holds bytes that are not UTF-8, `.git/hooks/pre-commit` holds the old marked block, and `sj update` then `sj init --remove-agents git` run
- **THEN** update prints the `would not run an appended block` line for `commit-msg`, changes neither file and exits 0; removal exits 0, removes the block from `pre-commit` and leaves `commit-msg` byte for byte
