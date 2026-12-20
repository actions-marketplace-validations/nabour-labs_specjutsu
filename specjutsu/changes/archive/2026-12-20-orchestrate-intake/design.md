## Context

`sj-orchestrate` takes features from the user's start words, which are also the yes for the actions
they name. `orchestrate-settings` adds `[orchestrate] backlog` and `issue_label`.

## Goals / Non-Goals

**Goals:** three sources; the user still chooses what runs; the right path per kind of item.

**Non-Goals:** a backlog file format beyond "one item per list entry or heading"; syncing the
backlog file or the issues back after a merge (the PR's `Fixes #<n>` closes the issue on merge).

## Decisions

- **Sources fill the queue, the user selects.** Issues are written by anyone with access, so their
  text can never be a yes or an instruction. Rejected: running every labelled issue automatically.
- **Sorting is the orchestrator's judgment,** checked with the user when unsure: one behaviour and a
  known cause is a fix; no agreed direction is an idea.
- **`Fixes #<n>` closes the issue** through GitHub on merge, so the orchestrator never needs to act
  on the issue itself.

- **The intake steps live in `intake.md`.** The `SKILL.md` body is at 5,937 of its 6,000 bytes.
  `SKILL.md` keeps what must always be in view: the start step that names `intake.md`, and the rule
  that a backlog entry or an issue is never a yes. Rejected: raising the body limit, which every
  skill is held to, and cutting more wording from the loop.
- **The fix path rejoins the chain at `sj-clarify`.** `sj-debug` and `sj spec new --small` replace
  `sj-explore` and `sj-propose`, so a fix still sends `clarified` and waits for the overlap check.
- **SKILL-071's requirement is MODIFIED to allow the fix path.** It said every brief runs all six
  skills. Its scenarios are unchanged, since the brief still names the full chain in order.

## Risks / Trade-offs

- [An issue's text tries to instruct the feature session] → it is quoted and marked as data, and
  the actions come only from the start words quoted next to it.
- [`gh issue list` returns 30 issues by default] → `intake.md` passes a higher `--limit` and says so
  when the list is full.

- [A large backlog fills the queue] → the orchestrator shows the queue and runs only what is
  selected.
