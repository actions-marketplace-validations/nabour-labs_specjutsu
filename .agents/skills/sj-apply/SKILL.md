---
name: sj-apply
description: Use when implementing a change's tasks — "start implementing", "continue", "work through the tasks". Runs the test-first loop per task with sj next, sj test and sj task done, with a test-writer and an implementer (or one subagent for both) and a fresh reviewer.
---

# Implement a change, test first, reviewed

You are the controller: don't write code; hand out tasks, judge reviews, close them.

**Subagents.** Dispatch `sj-tests`, `sj-implement`, `sj-single` and `sj-review` by name, on
`specjutsu.toml`'s `[models]`. Without them, use a general subagent, same prompt.

**Review settings.** Follow the `review:` line of `sj next`
(`review: per-task, final, 3 rounds`): `plan` adds the plan review, `per-task`
reviews each task, `final` runs the final review, and `<N> rounds` caps each fix loop.

## Plan review (when `review:` lists `plan`)

Before the first task, start `sj-review` with the `sj-review` skill in plan mode. Fix its
findings with `sj-propose` before any test.

## The loop, one task at a time

### 1. Get the task

If `sj status` shows `approval: changed`, or `approval: unapproved` in strict mode, stop
and ask the user; on a yes, run `sj spec approve <change>`.

Run `sj next <change>`; before a no-scenario task, note `git rev-parse HEAD` for its
review's `--since`. A brief is `sj next <change> --task <N> --brief <stage>`.
It fills the stage's prompt (`test-writer-prompt.md`, `implementer-prompt.md`,
`single-prompt.md`, `task-reviewer-prompt.md`, `re-review-prompt.md`). Send it unchanged, adding only earlier tasks' interfaces or decisions the code
doesn't show, or a re-review's findings.

Follow its `pairing:` line. `split`: steps 2 and 3. `single`: send `sj next --brief single`
to `sj-single` (statuses as in step 3; a wrong committed test goes to `sj-tests`), then step 4.

### 2. Tests: `sj-tests`

Send `sj next --brief tests`. It reads `writing-good-tests.md`, writes the failing tests,
records red with `sj test <ID>` and commits `test(<ID>): red`. A `**FOR ALL**` scenario
needs a property test (`proptest`, `Hypothesis`, `fast-check`), or the gate fails it
(`not-property`).

### 3. Code: `sj-implement`

Send `sj next --brief implement`. It makes the tests pass without editing them and commits
`feat(<ID>): green`. Each reports one status:

- `DONE`: go on.
- `DONE_WITH_CONCERNS`: read them; settle correctness or scope concerns before review. A
  task reported `DONE_WITH_CONCERNS` is always reviewed.
- `NEEDS_CONTEXT`: answer fully and send it back to the same subagent. If a test passed
  before any code, the test or scenario is wrong: settle it first.
- `BLOCKED`: if the scenario is wrong, fix the spec with `sj-propose`; if the task is too
  big, split it in tasks.md; otherwise tell the user.

### 4. Review: a fresh reviewer subagent (when `review:` lists `per-task`)

Start `sj-review` with `sj next --brief review` (`--since` step 1's HEAD for a
no-scenario task); it must not have seen the work. Add no subagent reports, nor what to ignore.

Without `per-task`, skip this step unless the task is `single`, is a `(no-scenario: …)` task
that edits source, or was reported `DONE_WITH_CONCERNS`: those are always reviewed.

### 5. The fix loop: at most the `review:` rounds (default 3 rounds)

On `CHANGES_REQUESTED`, note `git rev-parse HEAD` and send the findings, as written, to
`sj-implement` (`sj-tests` for a test finding), never `sj-single`. Then start a fresh
`sj-review` with `sj next --brief re-review --since <that HEAD>`, the findings appended. The
first review is round 1. If the last round says `CHANGES_REQUESTED`, stop and tell the user
the open findings and each side's view. If a finding is wrong, say why next round;
don't drop it quietly.

### 6. Close the task

After `APPROVED` (if reviewed), check yourself:

```bash
sj verify <change>   # no problem line for its scenarios (or, with none, its diff)
sj task done <change> <task-number>
```

Only you run `sj task done`; never edit the checkbox.

## Parallel tasks

`sj next --parallel` lists `[P]` tasks in batches sharing no test file. Run a batch at
once, each with its own subagents and fix loop.

## Tasks with no scenario

Dispatch a `(no-scenario: …)` task without the test steps, to `sj-implement`. Do it yourself
only if it edits no source files. Run it on its own, not in a `[P]` batch. Always review a
`(no-scenario: …)` task that edits source files, whatever its stated reason; its brief has
the task line in place of scenario text. Review any other only if it changes behaviour or
files other than its stated kind.

For a decision the code should keep that no scenario describes, stop: add the scenario with
`sj-propose`, name it in the task in place of `(no-scenario: …)`, revert that code and redo
the task from step 1.

## Gate, once

After the last task, before any final review, commit and run `sj gate --base <default branch>`.
A `green-on-base` goes to `sj-tests`. Run it again if a fix changes a test or scenario.

## Final review (when `review:` lists `final`)

Start `sj-review` with the `sj-review` skill in final mode (what
crosses tasks), giving it the `review:` line, over `git diff <base>...HEAD`; with
`per-task`, tell it each task was reviewed on its own. Send blocking and should-fix findings
through the fix loop. Tell the user any finding you won't fix and why. Then `sj-verify`.

Without `final`, a fix after the task's review (e.g. `green-on-base`) goes to a fresh
`sj-review`.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "I watched it, I can review it." | You saw its reasoning; the reviewer must not. |
| "The implementer says tests pass." | A report is not evidence. Run `sj verify`. |
| "The ledger says proven, so it's right." | It proves order, not that the test checks the THEN. |
| "The implementer can fix the test." | Test findings go to `sj-tests`. |

## Red flags

Go back to the loop if:

- You're writing implementation code, or a green commit changed a test file.
- You're about to run `sj task done` without `APPROVED` on a reviewed task.
- Your reviewer prompt contains a subagent's summary or "don't flag".
- A test you didn't touch fails. Use `sj-debug`.
- Code with no scenario (a refactor, a build script) needs an exemption line in the
  proposal; ask the user.
<!-- specjutsu:generated 0ade4341c9bf243d -->
