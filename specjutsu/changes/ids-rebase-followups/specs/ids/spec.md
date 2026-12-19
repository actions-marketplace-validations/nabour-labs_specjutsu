## MODIFIED Requirements

### Requirement: sj ids rebase refuses what it can't renumber safely
`sj ids rebase` SHALL exit 2 and change no file when `<ref>` names no commit, when a git
merge, rebase, cherry-pick, revert or `git am` is in progress (its scenarios would look like the branch's own), or when the
branch's side of a clash is not in an open change, such as a scenario already archived into
`specs/`. The message SHALL name the ID and its file, and say to renumber it by hand. An operation in
progress SHALL be named as git names it: `git am` stopping on a patch is not called a rebase.

#### Scenario: IDS-036 An unknown base is refused
- **WHEN** `sj ids rebase --base no-such-branch` runs
- **THEN** it exits 2 naming `no-such-branch`, and no file changes

#### Scenario: IDS-037 A clash outside an open change is refused
- **WHEN** `feature` has archived its change, so `MATH-002 Multiplies` is in
  `specs/math/spec.md`, `main` has `MATH-002 Subtracts`, and `sj ids rebase --base main` runs
- **THEN** it exits 2 naming `MATH-002` and `specs/math/spec.md` and saying to renumber it by
  hand, and no file changes

#### Scenario: IDS-044 A merge in progress is refused
- **WHEN** `feature` runs `git merge main` and stops on a conflict, so the merge is not committed,
  and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a merge is in progress and to commit or abort it first, and no file
  changes

#### Scenario: IDS-046 A rebase in progress is refused
- **WHEN** `feature` runs `git rebase main` and stops on a conflict, and `sj ids rebase --base main`
  runs
- **THEN** it exits 2 saying a rebase is in progress and to commit or abort it first, and no file
  changes

#### Scenario: IDS-047 [keep] A cherry-pick in progress is refused
- **WHEN** `feature` runs `git cherry-pick` of `main`'s commit that took `MATH-002 Subtracts` and
  stops on a conflict, and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a cherry-pick is in progress and to commit or abort it first, and no
  file changes

#### Scenario: IDS-048 A revert in progress is refused
- **WHEN** `feature` runs `git revert` of a commit and stops on a conflict, so `REVERT_HEAD` exists,
  and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a revert is in progress and to commit or abort it first, and no file
  changes

#### Scenario: IDS-049 A git am in progress is named as such
- **WHEN** `feature` runs `git am` of a patch made from `main`'s commit and it stops on a conflict,
  and `sj ids rebase --base main` runs
- **THEN** it exits 2 saying a `git am` is in progress and to commit or abort it first, does not
  call it a rebase, and no file changes
