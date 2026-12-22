---
name: sj-retro
description: Use when a change's PR has merged — "run a retro", "what went wrong", "learn from this change". Turns the change's evidence into proposed changes to the project's own principles, [models], [review] and templates, each applied only on the user's yes.
model: claude-opus-5-5
effort: medium
---

# Learn from a merged change

A retro turns what went wrong in a change into improvements the project can keep.

## When to run

Run it once the change's PR has merged. Outside a batch, run it from the change's worktree
and before that worktree is removed, because the change's ledger lives there.

For a change already archived, read it from `<spec_root>/changes/archive/`.

## Read the evidence

For the change, read:

- `sj ledger`: scenarios that went red more than once, or green without a red.
- The review rounds: the `fix(<ID>)` commits, each `CHANGES_REQUESTED` verdict, and tasks
  that reached `max_rounds`.
- Subagent statuses: every `BLOCKED`, `NEEDS_CONTEXT` and `DONE_WITH_CONCERNS`, with its reason.
- The `sj-clarify` questions, and how the user answered them.
- The building session's last report.
- `sj usage <change> --json`: the tokens each stage used. It reads Claude Code sessions
  only. When `sj usage` finds no session, go on without usage. Do the same when `sj usage` is
  missing (it was added in sj 0.8.0) or fails.
- The PR's comments: `gh pr view <pr> --comments`.

## Turn findings into proposals

Turn each finding into one improvement. Write each proposal with the evidence it rests on: the
scenario ID, commit, verdict or message. Drop a finding no evidence supports.

A `[models]` proposal cites the stage's tokens, or without usage that stage's review rounds
or repeated reds.

## Where proposals go

Propose changes only to what the project owns:

- `<spec_root>/principles.md`, through `sj-principles`, for a standing rule.
- `[models]` in `specjutsu.toml`, for a role that needs a stronger or cheaper model.
- `[review]` in `specjutsu.toml`, for review rounds or depth.
- The project's templates (`sj templates`), for a proposal, design or tasks shape.

Never edit the skills or agents `sj update` writes under `.claude/` or `.agents/`, because
`sj update` replaces them, or keeps a hand-edited copy frozen so it no longer gets fixes.

A lesson about specjutsu's own skills or agents becomes an issue-ready report: a title, what
happened, the evidence, and the suggested change.

File that report upstream only on the user's yes.

## Ask, then apply

List the proposals to the user, numbered, each with its evidence.

Apply a proposal only on the user's yes for that proposal. A yes to one is not a yes to the
rest.

Unanswered proposals stay recorded, unapplied. Archiving and cleanup go ahead anyway.

## Record what is left

Outside a batch, write unanswered proposals and issue-ready reports to
`<spec_root>/changes/archive/<date>-<change>/retro.md`.

Commit that file and the approved changes on their own branch, started from the latest
`origin/<default>` after `git fetch`, for a follow-up PR. Ask before the push and again
before opening the PR, as `sj-finish` does.

When there is nothing to record or apply, make no branch, no PR and no file.

## In a batch

For a feature in a batch with a batch record, run it from the orchestrator's session,
not the feature's worktree:

- Read the feature's `QUESTION`, `BLOCKED` and `note:` messages (`STATUS <feature> note: …`)
  in the batch record.
- Read the ledger with `sj ledger --root <feature worktree>`. Don't edit the feature's
  worktree.
- Write unanswered proposals and issue-ready reports to the batch record, not to an archive
  file.
- In a batch, run `sj usage` only when `[orchestrate]` has `usage = true`.
<!-- specjutsu:generated ade2894386f37134 -->
