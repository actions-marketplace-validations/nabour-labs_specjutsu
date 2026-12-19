# Retro

The orchestrator runs this retro for each feature once its PR is merged, before it records
usage and archives the feature session. It turns what went wrong into improvements the project
can keep.

## Read the evidence

For the feature's change, read:

- `sj ledger`: scenarios that went red more than once, or green without a red.
- The review rounds: the `fix(<ID>)` commits, each `CHANGES_REQUESTED` verdict, and tasks
  that reached `max_rounds`.
- Subagent statuses: every `BLOCKED`, `NEEDS_CONTEXT` and `DONE_WITH_CONCERNS`, with its reason.
- The questions `sj-clarify` asked, and how the user answered them.
- The feature's `QUESTION`, `BLOCKED` and `note:` messages (`STATUS <feature> note: …`) in the
  batch record.
- The feature session's last report.

## Turn findings into proposals

Turn each finding into one improvement. Write each proposal with the evidence it rests on: the
scenario ID, commit, verdict or message. Drop a finding no evidence supports.

## Where proposals go

Propose changes only to what the project owns:

- `<spec_root>/principles.md`, through `sj-principles`, for a standing rule.
- `[models]` in `specjutsu.toml`, for a role that needs a stronger or cheaper model.
- `[review]` in `specjutsu.toml`, for review rounds or depth.
- The project's templates (`sj templates`), for a proposal, design or tasks shape.

Never edit the skills or agents `sj update` writes under `.claude/` or `.agents/`, because
`sj update` replaces them, or keeps a hand-edited copy frozen so it no longer gets fixes.

A lesson about specjutsu's own skills or agents becomes an issue-ready report in the batch
record: a title, what happened, the evidence, and the suggested change.

File that report upstream only on the user's yes.

## Ask, then apply

List the proposals to the user, numbered, each with its evidence.

Apply a proposal only on the user's yes for that proposal. A yes to one is not a yes to the
rest.

Unanswered proposals stay listed in the batch record, unapplied. Archiving goes ahead anyway:
the feature is archived whether or not every proposal has an answer.
<!-- specjutsu:generated d95eb7d4f55886c5 -->
