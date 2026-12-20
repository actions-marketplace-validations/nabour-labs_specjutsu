# Usage

The orchestrator follows this file only with `usage = true` in `[orchestrate]`. With `usage`
false or absent, it runs no `sj usage` and records no usage.

## Each feature

For each feature, after its retro and before archiving its session, record its usage:
`sj usage --json --session <feature session> --branch <b>`, with a `--branch` for each branch
the `DONE` message names. Their union covers helper branches. Put it in the batch record.

## The token budget

`token_budget` in `[orchestrate]` is the tokens one feature may use. It applies only with
`usage = true`. On each `STATUS` from a feature, run
`sj usage --json --session <feature session>`; if its total is over `token_budget`, hold the
feature (tell its session to pause) and ask the user whether to raise the budget, continue or
stop it. Send go only on the user's answer.

## The orchestrator

At the end of the batch, record the orchestrator's own usage with `sj usage --session` and its
session id (from `get_session`). Show the totals and put them in the batch record.
<!-- specjutsu:generated 4bbff951ec958321 -->
