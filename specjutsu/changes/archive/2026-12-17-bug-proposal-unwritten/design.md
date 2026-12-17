## Context

`unwritten` compares each artifact with its resolved template; `--bug` writes `BUG_PROPOSAL` instead.

## Goals / Non-Goals

**Goals:** an untouched `--bug` proposal counts as unwritten.

**Non-Goals:** `--small` scaffolds (handled on `spec/small-changes`).

## Decisions

`authoring::BUG_PROPOSAL` becomes `pub(crate)`, and `unwritten` compares `proposal.md` with it as
well as with the template, for `proposal` only. Rejected: treating any proposal with a `Kind: bug` line as unwritten, which would
also flag a finished bug proposal.

## Risks / Trade-offs

A scaffold written by an older `sj` with different wording counts as written, as it does today.
