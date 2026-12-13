## Context

LOOP-100 and AUDIT-030 give opposite results for the same test.

## Goals / Non-Goals

**Goals:** LOOP-100 keeps proving that `sj verify` reports `assertion-free-test`.

**Non-Goals:** changing what `sj verify` or the audit reports.

## Decisions

1. **Move the helper to another file.** Rejected: a test with no assertion at all. It would pass
   on unfixed code, so the scenario's red run would be impossible.

## Risks / Trade-offs

- [The audit may one day follow helpers into other files] → LOOP-100 would then need another
  example.
