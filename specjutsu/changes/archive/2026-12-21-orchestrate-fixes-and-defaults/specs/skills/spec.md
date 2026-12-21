## ADDED Requirements

### Requirement: A batch runs features and fixes side by side
The installed `sj-orchestrate/SKILL.md` SHALL say that a batch may hold features and fixes at
the same time, and that a fix is scheduled like a feature: it waits for its dependencies, takes
one of the parallel slots, is held on an overlap, gets its scenario IDs reserved, sends the same
tagged messages and goes through the same merge gate. For a fix whose files are not known before
its root cause is found, the expected files SHALL be the files or folders the report points at,
and the `Files:` line the fix sends with `clarified` SHALL settle them.

#### Scenario: SKILL-134 Features and fixes share the slots and the checks
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its "Starting a feature" section says a batch may run features and fixes at the same time, that a fix takes a slot of the parallel limit and the same dependency, overlap, `sj ids reserve` and merge-gate steps as a feature, and that a fix's expected files are the area its report points at until its `Files:` line at `clarified` settles them

### Requirement: The fix path finds and records the root cause before it plans
The fix path in `sj-orchestrate/feature-brief.md` SHALL tell the session to run `sj-debug`'s
phases 1 to 3 to find the root cause and stop before Phase 4, then scaffold the change with
`sj spec new --small --bug <feature>`. It SHALL say to write the root cause and its evidence in
`proposal.md` (`## Why` and `## Current Behaviour`), to write one reproduction scenario with the
concrete failing values and a `[keep]` scenario for behaviour next to the bug that must not
change, and one task that names the scenarios, the file and function of the root cause and a
`Files:` line. `[keep]` scenarios SHALL NOT count toward the one scenario that lets a fix skip
approval. When the investigation finds no cause in the code, the session SHALL send a `QUESTION`
with what it ruled out and how, rather than plan a fix.

#### Scenario: SKILL-135 The fix path investigates before it scaffolds
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** its fix path names `sj-debug`'s phases 1 to 3, stopping before Phase 4, then `sj spec new --small --bug`; it says to write the root cause and its evidence in `proposal.md`, one reproduction scenario with the concrete failing values, a `[keep]` scenario, and a task naming the root cause's file and a `Files:` line; it says `[keep]` scenarios don't count toward the one scenario; and it says to send a `QUESTION` with what was ruled out when no cause is found in the code

### Requirement: The fix is made test-first at the root cause
The fix path in `sj-orchestrate/feature-brief.md` SHALL say that at `sj-apply` the reproduction
test must fail on base the way the report says and each `[keep]` test must pass on base, that the
fix goes at the root cause and not where the symptom showed, and that `sj test --affected` checks
nothing else broke. It SHALL say that after 3 failed fixes the session stops and sends a
`QUESTION` with what each attempt showed instead of trying a fourth, and that the PR body gives
the cause, why the existing tests missed it, and the fix.

#### Scenario: SKILL-136 The fix lands red, green and explained
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** its fix path says the reproduction test fails on base the way the report says and each `[keep]` test passes on base, that the fix goes at the root cause, names `sj test --affected`, says after 3 failed fixes to stop and send a `QUESTION` rather than a fourth attempt, and says the PR body gives the cause, why the tests missed it and the fix

## MODIFIED Requirements

### Requirement: sj-apply reviews every task with a fresh subagent
`sj-apply` SHALL send each task, sequential or `[P]`, to an implementer subagent using `implementer-prompt.md`, then to a fresh task-reviewer subagent using `task-reviewer-prompt.md`. Findings SHALL go back to the implementer and then to a fresh re-reviewer using `re-review-prompt.md`, for at most `[review] max_rounds` rounds (default 2 rounds) before the agent asks the user. Only the main agent SHALL run `sj task done`, and only after the reviewer approves. When every task is done and the `review:` line lists `final`, `sj-apply` SHALL run `sj-review` over the whole change in a fresh subagent.

#### Scenario: SKILL-011 sj-apply names the per-task review loop
- **WHEN** the skill check reads an `sj-apply` that has the main agent review the diffs itself, names no `task-reviewer-prompt.md` or `re-review-prompt.md`, and gives no round limit
- **THEN** the check reports `sj-apply: does not name task-reviewer-prompt.md`, `sj-apply: does not name re-review-prompt.md`, `sj-apply: does not send each task to a fresh reviewer subagent` and `sj-apply: does not limit the fix loop to 2 rounds`, and the shipped `sj-apply` reports none of them

#### Scenario: SKILL-012 The task reviewer works from evidence, not the implementer's report
- **WHEN** the skill check reads a `task-reviewer-prompt.md` that passes on the implementer's summary and never names `sj verify`
- **THEN** the check reports `sj-apply: task-reviewer-prompt.md does not name sj verify` and `sj-apply: task-reviewer-prompt.md does not say to ignore the implementer's report`; the shipped prompt names the scenario text, `git diff`, `sj verify`, the question whether the test fails without the change, and the verdicts `APPROVED` and `CHANGES_REQUESTED`

#### Scenario: SKILL-013 The implementer reports a status and never closes the task
- **WHEN** the skill check reads an `implementer-prompt.md` that tells the implementer to run `sj task done`
- **THEN** the check reports `sj-apply: implementer-prompt.md runs sj task done`; the shipped prompt names `sj test` and the statuses `DONE`, `DONE_WITH_CONCERNS`, `BLOCKED` and `NEEDS_CONTEXT`

### Requirement: sj-orchestrate drives each feature through the chain in its own session
The installed `sj-orchestrate` skill SHALL start one Claude Code session per feature, each in
its own git worktree on branch `spec/<feature>` based on a freshly pulled default branch, with
the brief in `feature-brief.md`. That brief SHALL tell the session to run `sj-explore`,
`sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order (a fix runs
`sj-debug` to find the root cause and `sj spec new --small --bug` in place of `sj-explore` and
`sj-propose`, then goes on from `sj-clarify`), to send every open decision to the orchestrator as a `QUESTION` and wait rather than ask the user or guess, to
stop at a green PR and never merge, and after `MERGED` to stop its own background processes and
send `DONE` without archiving itself. When starting a session is refused because the turn was started by another
session's message, the skill SHALL say to offer the session as a card for the user to start
and to tell the user, not to retry.

#### Scenario: SKILL-071 The feature brief runs the whole chain in order
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it names `sj-explore`, `sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order and the worktree on `spec/<feature>`, says open decisions go to the orchestrator as `QUESTION` and never straight to the user, says never to merge, and says to send `DONE` after `MERGED` without archiving itself

#### Scenario: SKILL-072 A refused start becomes a card, not a retry
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says that when starting a session is refused on a turn another session's message started, it offers the session as a card, tells the user, and does not retry

### Requirement: sj-orchestrate sorts each item before it starts
The orchestrator SHALL sort each item, before it shows the queue, into a feature (the full chain),
a fix with one reproduction scenario (the brief's fix path: `sj-debug` for the root cause,
then `sj spec new --small --bug`) or an idea still
too vague to plan, which it explores with the user through `sj-explore` before starting it as a
feature or a fix. When unsure, it SHALL ask the user.

#### Scenario: SKILL-097 Feature, fix or idea
- **WHEN** the installed `sj-orchestrate/intake.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `intake.md` names the three kinds, `sj-explore` with the user for an idea, and asking the user when unsure, and `feature-brief.md` has a fix path naming `sj-debug` and `sj spec new --small` that goes on to `sj-clarify`
