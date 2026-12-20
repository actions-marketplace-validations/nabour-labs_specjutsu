## Context

`sj-orchestrate` runs in the Claude desktop app, whose `set_remote_control` tool links a session to
the user's account. Before it makes a new link, the app asks the user in a box on their computer.
`SKILL.md` is at its 6,000-byte body limit, and the open change `orchestrate-model` will also add
to its start step and to `feature-brief.md`.

## Goals / Non-Goals

- Goals: Remote Control on at the start of each batch; spec approval always from the user.
- Non-Goals: a setting for Remote Control; turning it on for feature sessions; turning it off at
  the end of the batch; changing what `sj spec approve` does.

## Decisions

- **Remote Control is the first start step.** The user has just started the skill, so they are at
  the computer to confirm. Rejected: after the queue is built, when they may have left.
- **No `[orchestrate]` key for it.** The app already asks, and a no is respected for the batch.
  Rejected: a key, which is one more thing to keep in step for a one-click choice.
- **Approval is a `QUESTION`, not a new tag.** The user's quoted answer already travels that way.
  The skill adds that this one is never answered by the orchestrator.
- **Start words don't approve specs.** They are said before the scenarios exist. Rejected: letting
  "approve the specs yourself" count, which would approve text the user never saw.
- **The user sees the scenarios, not a list of names.** They may be on a phone with no view of the
  worktree, so the question carries each WHEN and THEN and the orchestrator passes it on as sent.
- **A fix that grows loses the skip.** `Size: small` would otherwise exempt a larger change from
  the approval checks too.
- **The approval comes once, after `sj-clarify` and before `clarified`.** `sj-propose` also ends
  by asking, which would ask twice, the first time while questions are still open. The wait for
  the orchestrator's go stays last, so a feature that gets its go can start `sj-apply`. Only that
  feature waits for the answer; the others go on.
- **Room in `SKILL.md`** comes from shortening sentences that repeat another rule or a reference
  file. No rule is dropped. It should end at 5,900 bytes or less, to leave `orchestrate-model` some.

## Risks / Trade-offs

- Each feature now stops at least once for the user, and again if its scenarios change, for
  example after the plan review. That is the point of approval; Remote Control lets them answer
  from their phone.
- `orchestrate-model` edits the same two files. Whichever merges second settles the text conflict.
