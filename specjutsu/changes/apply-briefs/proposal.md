## Why

Each task in `sj-apply` costs the controller several reads and a hand-assembled prompt per
subagent: it opens the prompt file, pastes the `sj next` output into it, works out the task's
commits for the reviewer (`git log --grep` for a `[P]` task), and fills the remaining angle
brackets. Transcripts show this is where controller tokens go between dispatches, and where
briefs drift (a missing commit range, a summary the reviewer must not see). The subagents then
re-read their prompt files and `writing-good-tests.md` every task, and some poll slow tests
with `sleep`.

`sj` already knows everything a brief needs. Printing it makes the controller's work one
command per dispatch, and the same text every time.

## What Changes

- `sj next --task <N>` reports a named open task instead of the first one, for `[P]` batches.
- `sj next --brief tests|implement|review|re-review` prints the stage's prompt from the
  installed `sj-apply` skill with the task filled in: the change, the task number, the
  `sj next` output, the spec root, and for the reviewers the task's commits and their base.
  `--since <commit>` sets the commits for a re-review or a task with no scenario.
- The four prompt files lose their fill-in fields for things `sj` fills, and the re-review
  prompt ends with the line the controller appends the findings after.
- The `sj-tests`, `sj-implement` and `sj-review` agents say the brief is complete (no change
  folder, no prompt files to open) and never to wait on a command with `sleep`.
- `sj-apply` dispatches with `sj next --brief`, and aims the final review at what crosses
  tasks, since each task was reviewed on its own.
- `writing-good-tests.md` is cut to at most 6,000 bytes, keeping its sections.

## Capabilities

### New Capabilities

### Modified Capabilities

- loop: `sj next --task` and `sj next --brief`.
- adapters: the Claude Code subagents read the brief and never sleep-poll.
- skills: `sj-apply` dispatches with briefs; a smaller `writing-good-tests.md`.

## Impact

- crates/sj-core/src/agent_loop/next.rs (task choice, brief), crates/sj-cli/src/main.rs (flags).
- skills/sj-apply/*.md and their copies; crates/sj-adapters/assets/claude/agents/*.md.
- site/manual.html, README.md, CHANGELOG.md.
