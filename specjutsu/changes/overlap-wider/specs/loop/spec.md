## ADDED Requirements

### Requirement: sj status --worktrees names a requirement two changes edit
`sj status --worktrees` SHALL print `overlap <a> <b>: requirement <capability>: <name>` when open
changes in different worktrees both have that requirement of that capability under MODIFIED or
REMOVED, or as the FROM name under RENAMED. Two changes that only add requirements to the same
capability SHALL NOT overlap for that.

#### Scenario: LOOP-214 Two changes edit the same requirement
- **WHEN** change `a` in `../app-a` has `Login tokens expire` of capability `auth` under MODIFIED, change `b` in `../app-b` has it under REMOVED, change `c` in `../app-c` only adds a requirement to `auth`, and no `Files:` globs meet
- **THEN** `sj status --worktrees` prints `overlap a b: requirement auth: Login tokens expire` and no `overlap` line naming `c`

### Requirement: sj status --worktrees names files a branch changed without listing them
For each worktree, `sj status --worktrees` SHALL take the files that differ from its merge-base
with the base (`--base`, default as `sj next`), uncommitted and untracked ones included, and leave
out the spec root. They SHALL count for each change whose own folder the worktree also changed,
under `changes/` or `changes/archive/`, except those the open change's own `Files:` globs match.
Where they meet a `Files:` glob, or such a file, of another change in another worktree, it SHALL
print one line per pair of changes and glob, `overlap <a> <b>: <path> (changed in <a>) ~ <glob>`,
with ` +<n> more` after the first path when there are others, and `(changed in <b>)` after a path
on the second side. When no base resolves, it SHALL print `changed files not compared: no base
(pass --base <rev>)` and everything else as usual.

#### Scenario: LOOP-215 An unlisted changed file counts
- **WHEN** the branch of `a` in `../app-a` changed `README.md`, `docs/a.md` and `docs/b.md` with only `Files: src/a.rs`, and `b` in `../app-b` has `Files: README.md, docs/**`
- **THEN** `sj status --worktrees` prints `overlap a b: README.md (changed in a) ~ README.md` and `overlap a b: docs/a.md +1 more (changed in a) ~ docs/**`

#### Scenario: LOOP-216 A change archived on an unmerged branch still counts
- **WHEN** the branch of `a` in `../app-a` changed `src/a.rs` and archived `a`, and `b` in `../app-b` has `Files: src/**`
- **THEN** `sj status --worktrees` prints `overlap a b: src/a.rs (changed in a) ~ src/**`, and once the base contains that branch it prints no `overlap` line

#### Scenario: LOOP-217 No base is said, not an error
- **WHEN** `sj status --worktrees` runs in a repository where none of the default bases resolves, with the changes of LOOP-183
- **THEN** it prints `changed files not compared: no base (pass --base <rev>)`, still prints the `overlap a b` line of LOOP-183, and exits 0

### Requirement: Shared files do not make an overlap
A pair SHALL meet only on shared files when one side is a path, or a glob equal to a listed one,
that `[overlap] shared` of the worktree sj runs in matches. Such a pair SHALL NOT print an
`overlap` line; sj SHALL print one `shared <a> <b>: <path>, <path>` line per pair of changes
instead, after the overlaps.

#### Scenario: LOOP-218 A shared file is named apart
- **WHEN** `specjutsu.toml` has `[overlap] shared = ["CHANGELOG.md", "docs/*.md"]`, `a` in `../app-a` has `Files: CHANGELOG.md, docs/a.md, src/**`, and `b` in `../app-b` has `Files: CHANGELOG.md, docs/**, src/b.rs`
- **THEN** `sj status --worktrees` prints `overlap a b: src/** ~ src/b.rs` as the only `overlap` line, and `shared a b: CHANGELOG.md, docs/a.md`

### Requirement: The worktrees JSON gives each overlap its kind
In `sj status --worktrees --json` each `overlaps` entry SHALL have `changes` and a `kind`: `files`
with `globs`; `requirement` with `capability` and `requirement`; or `changed` with `paths` (all of
them), `changed_in` and `with`. Shared pairs SHALL be in a separate `shared` array with `changes`
and `paths`.

#### Scenario: LOOP-219 JSON kinds
- **WHEN** the user runs `sj status --worktrees --json` in the setups of LOOP-183, LOOP-214, LOOP-215 and LOOP-218
- **THEN** the `overlaps` entries have `kind` `files`, `requirement` and `changed` with those fields, the `docs/**` entry's `paths` is `["docs/a.md", "docs/b.md"]`, and the pair on `CHANGELOG.md` is in `shared` and not in `overlaps`

### Requirement: A planned feature's files can be checked before it has a change
`sj status --worktrees --planned <glob>` (repeatable) SHALL compare the globs with the `Files:`
globs of every open change and the changed files above, in every worktree, the current one
included. It SHALL print only `overlap planned <change>: …` and `shared planned <change>: …` lines
in the same forms, the `no Files: line in <change>` lines and the no-base line, or
`no overlap with planned` when there is no `overlap` line. With `--json` the object SHALL have only
`overlaps` and `shared`. `--planned` without `--worktrees` SHALL be a usage error.

#### Scenario: LOOP-220 A planned feature that overlaps
- **WHEN** `a` in `../app-a` has `Files: src/ids.rs`, and `sj status --worktrees --planned 'src/ids*' --planned site/index.html` runs
- **THEN** it prints `overlap planned a: src/ids* ~ src/ids.rs`, no worktree block and no `no overlap with planned`

#### Scenario: LOOP-221 A planned feature that is clear
- **WHEN** `a` in `../app-a` has `Files: src/ids.rs`, `d` in `../app-d` has no `Files:` line, and `sj status --worktrees --planned site/index.html` runs
- **THEN** it prints `no overlap with planned` and `no Files: line in d`

## MODIFIED Requirements

### Requirement: sj status --worktrees names overlapping files between parallel changes
`sj status --worktrees` SHALL compare the `Files:` globs of the open changes' `tasks.md` across
different worktrees, and print one `overlap <change> <change>: <glob> ~ <glob>` line for each
pair of globs that can match the same path, once per pair even when a glob repeats across task
groups, except a pair that meets only on `[overlap] shared` files. The same change open in two worktrees (a branch stacked on another) SHALL NOT be
compared with itself. Two globs SHALL be taken to overlap when the part of
one before its first `*`, `?` or `[` is a prefix of the other's, or the reverse. A change with no
`Files:` line SHALL be named in one `no Files: line in <change>` line, since its reach is unknown.
The JSON SHALL have an `overlaps` array with `changes` and `globs` per such pair.

#### Scenario: LOOP-183 Overlapping globs in two worktrees are named
- **WHEN** change `a` in `../app-a` has `Files: crates/sj-core/src/gain.rs, README.md`, change `b` in `../app-b` has `Files: crates/sj-core/src/**`, and change `c` in `../app-c` has `Files: site/**`
- **THEN** `sj status --worktrees` prints `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` and no overlap line naming `c`

#### Scenario: LOOP-185 No repeated lines and no change against itself
- **WHEN** change `a` is open in both `../app-a` and `../app-s` (a branch stacked on `spec/a`), its `tasks.md` lists `crates/sj-core/src/gain.rs` in two task groups, and change `b` in `../app-b` has `Files: crates/sj-core/src/**`
- **THEN** `sj status --worktrees` prints no `overlap a a:` line, and the line `overlap a b: crates/sj-core/src/gain.rs ~ crates/sj-core/src/**` appears once for each worktree holding `a`, never twice for the same worktree

#### Scenario: LOOP-186 JSON lists the overlaps
- **WHEN** the user runs `sj status --worktrees --json` in the setup of LOOP-183
- **THEN** the object has an `overlaps` array with one entry whose `changes` is `["a", "b"]` and whose `globs` is `["crates/sj-core/src/gain.rs", "crates/sj-core/src/**"]`

#### Scenario: LOOP-184 A change without a Files line is named
- **WHEN** change `d` in `../app-d` has a `tasks.md` with no `Files:` line
- **THEN** `sj status --worktrees` prints `no Files: line in d`
