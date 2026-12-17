## Context

The `review:` line comes from `[review]` alone today (`ReviewSettings` in next.rs) and
`sj-apply` does what it says. `sj instructions` picks the first of proposal, specs, design,
tasks that is missing or still its template, so simply not writing design.md would make it
ask for one forever.

## Goals / Non-Goals

**Goals:** fewer steps for a one-scenario fix, with every diff still read by a fresh reviewer
once.

**Non-Goals:** one subagent writing both tests and code (`pairing`, a later change); changing
the gate or what counts as proof; detecting automatically that a change is small.

## Decisions

1. **`sj next` decides about `final`, from tasks.md.** Exactly one task, checked or not, that
   names a scenario, with `per_task` on. A task split later brings `final` back by itself.
   Rejected: a rule in the skill, which the controller would have to count and remember.
2. **The one task must name a scenario.** A lone `(no-scenario: …)` task is not always
   reviewed, so dropping `final` there could leave the change with no review at all.
3. **A fix after the review is reviewed.** The gate runs after the task's review. If it sends
   a test back to `sj-tests`, or anything else is fixed afterwards, the final review used to
   be what read that fix. Without `final`, `sj-apply` starts a fresh reviewer on it.
4. **Smallness is a line in proposal.md.** `Size: small`, next to where `Exempt:` and `Kind:`
   lines already live. Leaving the small path is deleting the line. Rejected: inferring it
   from a missing design.md, which is also what an unfinished full change looks like.
5. **A principle deviation is never small.** Reviewers look for deviations under
   `## Principles` in design.md. Making that a reason to take the full path avoids a second
   home for them.
6. **Final mode narrows only when tasks were reviewed.** With `per_task = false` the final
   review is the only one, so it stays a full review.
7. **`--small` is chosen, not detected.** Scenario and task counts don't exist yet when the
   change is scaffolded. The criteria live in the skills.

## Risks / Trade-offs

- A one-task change loses the second pair of eyes on its diff. Accepted: it is the same diff,
  and `[review]` users who want two passes can split the task.
- `sj-apply` and `sj-propose` are both close to the 6,000-byte skill limit. Their tasks have to
  cut existing wording as well as add.
