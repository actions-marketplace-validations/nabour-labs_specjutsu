---
name: sj-apply
description: Use when implementing a change's tasks — "start implementing", "continue", "work through the tasks". Runs the test-first loop per task with sj next, sj test and sj task done, with a test-writer, an implementer and a fresh reviewer subagent for every task.
---

# Implement a change, test first, reviewed

The ledger proves a failing `sj test` run came before a passing one, and CI checks it on
the base branch. It can't prove the test is any good: that's for the reviewer.

You are the controller. Don't write the code; hand out tasks, judge reviews, close tasks.

**Subagents.** Dispatch `sj-tests`, `sj-implement` and `sj-review` by name; they run on
the `[models]` of `specjutsu.toml`. Without them, use a general subagent, same prompt.

**Review settings.** `sj next` prints a `review:` line, such as
`review: per-task, final, 3 rounds`. Follow it: `plan` adds the plan review, `per-task`
reviews each task, `final` runs the final review, and `<N> rounds` caps each fix loop.

## Plan review (when `review:` lists `plan`)

Before the first task, start `sj-review` with the `sj-review` skill in plan mode. Fix its
findings with `sj-propose` before any test.

## The loop, one task at a time

### 1. Get the task

```bash
sj next <change>
git rev-parse HEAD  # BASE: the commit before this task
```

Its output is the brief. Don't add the change folder, history or a summary.

### 2. Tests: `sj-tests`

Give it `test-writer-prompt.md`, `writing-good-tests.md`, the `sj next` output, and only
earlier tasks' interfaces or decisions it can't see in the code. It writes the
failing tests, records red with `sj test <ID>` and commits `test(<ID>): red`. A
`**FOR ALL**` scenario needs a property test (`proptest`, `Hypothesis`, `fast-check`), or
the gate fails it (`not-property`).

### 3. Code: `sj-implement`

Give it `implementer-prompt.md`, the `sj next` output and the red commit. It makes the tests
pass without editing them and commits `feat(<ID>): green`. Both report one status:

- `DONE`: go on.
- `DONE_WITH_CONCERNS`: read them; settle correctness or scope concerns before review. A
  task reported `DONE_WITH_CONCERNS` is always reviewed.
- `NEEDS_CONTEXT`: answer fully and send it back to the same subagent. If a test passed
  before any code, the test or the scenario is wrong: settle it first.
- `BLOCKED`: if the scenario is wrong, fix the spec with `sj-propose`; if the task is too
  big, split it in tasks.md; otherwise tell the user.

### 4. Review: a fresh reviewer subagent (when `review:` lists `per-task`)

Start `sj-review` with `task-reviewer-prompt.md`; it must not have seen the work. Give it
the scenario text (or task line) from `sj next`, the principles file path and the task's
commits: `BASE..HEAD`, or for a `[P]` task only its own
(`git log --format=%H --grep='(<ID>' BASE..HEAD`). Not the subagents' reports, and nothing
on what to ignore. It runs `git diff` and `sj verify <change>` and answers `APPROVED` or
`CHANGES_REQUESTED` with `file:line` findings.

Without `per-task`, skip this step unless the task is a `(no-scenario: …)` task that edits
source or was reported `DONE_WITH_CONCERNS`: those are always reviewed.

### 5. The fix loop: at most the `review:` rounds (default 3 rounds)

On `CHANGES_REQUESTED`, note `git rev-parse HEAD` (PREVIOUS_HEAD) and send the findings, as
written, to `sj-implement` (to `sj-tests` for a finding about a test). Then start a fresh
`sj-review` with `re-review-prompt.md`, the findings and `PREVIOUS_HEAD..HEAD`. The first
review is round 1. If the last round still says `CHANGES_REQUESTED`, stop and tell the user
the open findings and each side's view. If a finding is wrong, say why in the next round;
don't drop it quietly.

### 6. Close the task

After `APPROVED` (if reviewed), check the evidence yourself: `sj verify` is the evidence.

```bash
sj verify <change>   # no problem line for its scenarios (or, with none, its diff)
sj task done <change> <task-number>
```

Only you run `sj task done`; never edit the checkbox. From the second task on, a red run may come after source changed
(`red only after source changed`): commit and run `sj gate --base <default branch>`; a
`green-on-base` goes back to `sj-tests`.

## Parallel tasks

`sj next --parallel` lists `[P]` tasks in batches sharing no test file. Run a batch at
once, each task with its own subagents and fix loop.

## Tasks with no scenario

Dispatch a `(no-scenario: …)` task without the test steps, to `sj-implement`. Do it yourself
only if it edits no source files. Run it on its own, not in a `[P]` batch. Always review a
`(no-scenario: …)` task that edits source files, whatever its stated reason: give the
reviewer the task line in place of scenario text. Review any other only if it changes
behaviour or files other than its stated kind.

For a decision the code should keep that no scenario describes, stop: add the scenario with
`sj-propose`, name it in the task in place of `(no-scenario: …)`, revert that code and redo
the task from step 1.

## Final review (when `review:` lists `final`)

When every task is done, start `sj-review` with the `sj-review` skill over
`git diff <base>...HEAD`. Send blocking and should-fix findings through the fix loop; there
is no task to close. Tell the user any finding you won't fix, and why. Then `sj-verify`.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "I watched the work, I can review it." | You saw its reasoning; the reviewer must not. |
| "The implementer says tests pass." | A report is not evidence. Run `sj verify`. |
| "The ledger says proven, so it's right." | It proves order, not that the test checks the THEN. |
| "The implementer can fix the test." | Test findings go to `sj-tests`. |

## Red flags

Go back to the loop if:

- You're writing implementation code, or the implementer changed a test file.
- You're about to run `sj task done` on a task the `review:` line or the rules above say to
  review, without `APPROVED`.
- Your reviewer prompt contains a subagent's summary or "don't flag".
- A test you didn't touch fails. Use `sj-debug`.
- The scenario is wrong or missing. Fix the spec first with `sj-propose`.
- Code with no scenario (a refactor, a build script) needs an exemption line in the
  proposal; ask the user.
<!-- specjutsu:generated f5001ac50fa3d79f -->
