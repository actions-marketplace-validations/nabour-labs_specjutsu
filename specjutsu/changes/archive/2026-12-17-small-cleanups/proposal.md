## Why

Three places still describe the loop as it was before the last few changes. The `sj instructions`
requirement says it picks the first artifact "identical to its template", but since #161 a
fresh `--bug` scaffold counts as an unwritten proposal too. LOOP-106 says "a change with an
open task", but since gate-once the default `review:` line only reads `per-task, final, 3 rounds`
when that task has no scenario (its test uses a `(no-scenario: docs)` task). And the `sj-review`
skill tells the reviewer to read `design.md`, which a small change doesn't have.

Size: small

## What Changes

- The `sj instructions` requirement names the `--bug` scaffold as an unwritten proposal.
- LOOP-106 says its task is a `(no-scenario: docs)` task, and is marked `[keep]`: same
  behaviour, same test.
- `sj-review` reads `design.md` only when the change has one.

## Capabilities

### Modified Capabilities

- `loop`

## Impact

`specjutsu/specs/loop/spec.md`, `skills/sj-review/SKILL.md` and its generated copies. No code.

Exempt: docs — wording of a requirement, a scenario and a skill; no behaviour changes.
