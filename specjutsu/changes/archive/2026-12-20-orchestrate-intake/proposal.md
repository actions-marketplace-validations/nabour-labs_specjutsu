## Why

`sj-orchestrate` takes its features only from the user's start words. Work also waits in a backlog
file and in GitHub issues, and the user wants the orchestrator to draw from all three. It also
treats every item as a full feature, though a one-scenario fix has a shorter path in specjutsu
(`sj spec new --small` and `sj-debug`), and an idea too vague to plan should be explored with the
user before a session is spent on it.

## What Changes

- The queue comes from the start words, the `[orchestrate] backlog` file and open issues with the
  `[orchestrate] issue_label` label (both from change `orchestrate-settings`). The user selects what
  runs; a backlog entry or an issue is never a yes.
- Each item is sorted into a feature, a fix (small path, `sj-debug`) or an idea (`sj-explore` with
  the user first).
- An issue's text goes into the brief quoted as data; the PR links it with `Fixes #<n>`; the
  orchestrator does not close or comment on issues without the user's yes.
- The steps live in a new reference file, `sj-orchestrate/intake.md`, named by the start step.
- README, `site/manual.html` and CHANGELOG describe the sources, and no longer say that `backlog`
  and `issue_label` are only checked.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: sj-orchestrate's intake.

## Impact

- `skills/sj-orchestrate/SKILL.md`, `feature-brief.md` and the new `intake.md` (registered in
  `crates/sj-adapters/src/claude.rs`), their synced and installed copies, and
  skill text tests.
- Depends on `orchestrate-settings` for `backlog` and `issue_label`.
