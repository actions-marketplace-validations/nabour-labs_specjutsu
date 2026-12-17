# Design

## Context

`sj-apply` dispatches by stage, with each stage's prompt printed by `sj next --brief`. Review
settings already reach the controller as a `review:` line of `sj next`. The pre-edit hook
blocks source edits until the task's scenarios have a red run, and the gate proves each test
fails on the base branch. Neither depends on who wrote the test.

## Goals / Non-Goals

- Goal: save the handover on tasks small enough that it dominates.
- Goal: no change in behaviour for a project that does not set `pairing`.
- Non-goal: choosing pairing per task in tasks.md.
- Non-goal: claiming `auto` is better. It ships off by default until it has been used.

## Decisions

1. **Default `split`.** `sj update` must not take a safeguard away from existing projects.
   Rejected: defaulting to `auto`.
2. **`auto` reads two facts: how many scenarios the task names, and whether that scenario has
   `FOR ALL`.** Both are in files, so the answer is the same on every run and testable. A
   scenario whose text cannot be found resolves to `split`. Rejected: "task size" estimated
   from the diff or the `Files:` globs, or left to the controller to judge.
3. **A `single` task still makes two commits**, `test(<ID>): red` then `feat(<ID>): green`.
   The ledger, review briefs, the commit-msg hook and the gate then need no changes.
   Rejected: one combined commit.
4. **`single` is always reviewed**, as a rule in `sj-apply` beside the two existing
   always-reviewed cases. The `review:` line keeps printing what is configured. Rejected:
   forcing `per-task` into the `review:` line. With `per_task = false` and `auto`, the final
   reviewer is handed that line and would narrow to what crosses tasks, although the `split`
   tasks were never reviewed.
5. **Only the first pass is single.** In the fix loop a finding about a test goes to
   `sj-tests` and one about code to `sj-implement`. Rejected: sending findings back to
   `sj-single`, which adds a second routing table and lets the author of a weak test be the
   one to decide it is fine.
6. **A new `sj-single` agent on the `tests` model.** Writing the test is the part where a
   weaker model does lasting damage. Rejected: reusing `sj-implement`, whose definition and
   recommended model assume the tests already exist; and a new `[models]` stage, which is
   another key to configure for little gain.
7. **The reviewer checks that green did not edit red's tests**, in both pairings. In `single`
   this is the main thing that replaces the handover. Rejected: enforcing it in the pre-edit
   hook, which would need the hook to know which phase of a task it is in.

## Risks / Trade-offs

- One agent can write a test shaped around the code it already intends to write. Red-first
  and the gate do not catch a test that is merely weak. The mandatory review is the guard,
  and it is why `split` stays the default.
- A `single` task saves a dispatch and gains a mandatory review. With `per_task = false` that
  can cost more than it saves.
- `sj-apply`'s skill body is close to its 6,000-byte limit. Task 3.1 has to cut wording to fit.
