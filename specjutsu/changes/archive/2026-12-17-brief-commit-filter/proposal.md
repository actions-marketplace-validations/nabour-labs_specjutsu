## Why

A review brief lists "the task's commits" and takes `<BASE>` from the first. Two things
spoil that. A `spec(...)` commit that names a scenario ID (87 in this repo's history) counts
as a task commit, so `<BASE>` can move before work the task never did. And a re-review of a
`[P]` task gets every commit since `--since`, including the fixes of its siblings; the
prompt only asks the reviewer to skip them, and it tells the reviewer to run
`git diff <BASE>..<HEAD>`, which holds them anyway.

## What Changes

- `sj next --brief review` no longer counts `spec` commits as a task's commits.
- `sj next --brief re-review --since` leaves out commits whose subject names scenario IDs
  and none of the task's. Commits that name no ID stay in.
- The implementer prompt asks for `fix(<ID>): …` on review fixes.
- The re-review prompt reads `git show <commits>` instead of `git diff <BASE>..<HEAD>`.

## Capabilities

### Modified Capabilities

- loop: the commits in a review brief.

### New Capabilities

- skills: review fixes name their scenario; the re-review reads the task's commits.

## Impact

`crates/sj-core/src/agent_loop/brief.rs`; the `sj-apply` `implementer-prompt.md` and
`re-review-prompt.md` (and their installed copies); the manual and CHANGELOG.
