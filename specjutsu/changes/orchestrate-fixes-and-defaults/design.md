## Context

The orchestrator brief has a fix path that swaps `sj-explore`/`sj-propose` for `sj-debug` plus
`sj spec new --small`, then rejoins the feature chain at `sj-clarify`. Stage models come from
`Stage::recommended` in `stages.rs`, which `sj init`/`sj adopt` write commented out; `MAX_ROUNDS`
is the built-in `[review] max_rounds`.

## Goals / Non-Goals

**Goals:** a fix runs report → root cause → one red test → fix → PR in a feature session, beside
features in the same batch; the recommended models and round limit match PR #225 everywhere.

**Non-Goals:** no change to the orchestrator's own recommended `[orchestrate]` models; no new
`sj spec new` template section for the root cause; no change to `sj-debug` outside a batch.

## Decisions

- **`--small --bug`, not `--small`.** A bug change gets `sj spec check`'s reproduction and `[keep]`
  checks (SPEC-041/042) and the gate's `keep-red-on-base`. Alternative: keep `--small` and repeat
  those rules in the brief; rejected, the tool already enforces them.
- **The root cause lives in `proposal.md` and the task line.** The test-writer and implementer
  subagents get the task from `sj next`; the task naming the root cause's file keeps the fix at
  the cause. A new template section was considered and left out to keep this change to skills.
- **`[keep]` scenarios don't count toward the one-scenario approval skip.** Otherwise every
  well-formed bug fix (reproduction + keep) would need approval.
- **3 failed fixes → `QUESTION`.** A feature session never talks to the user directly.
- **Defaults follow PR #225**, including `max_rounds = 2`, as the user chose.

## Risks / Trade-offs

- [Two rounds may stop a hard task earlier] → the agent asks the user, who can raise `max_rounds`.
- [Sonnet writing tests] → effort `high` for tests, and review stays on Opus as the safety net.
