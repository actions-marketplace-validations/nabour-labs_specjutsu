## Why

The user follows an orchestrated batch from their phone, but `sj-orchestrate` doesn't turn on
Remote Control: they have to remember to do it by hand for every batch.

Since `sj spec approve` landed, the chain also asks the user to approve each change's scenarios.
A feature session never asks the user directly, and neither `sj-orchestrate` nor its brief
mentions approval. The request would arrive as an ordinary `QUESTION`, which the orchestrator may
answer itself from the specs or docs. Only the user can approve a spec.

## What Changes

- `sj-orchestrate`'s first start step turns on Remote Control for its own session, before
  anything else, since the app asks the user to confirm. When that isn't possible it says so in
  one line and goes on.
- After `sj-clarify`, a feature session asks once for approval with a `QUESTION` giving its
  scenarios in full, and runs `sj spec approve <change>` only on the user's quoted yes. The
  orchestrator always takes that question to the user and shows the scenarios as sent. A
  one-scenario fix skips it, as `Size: small` changes do; a fix that grows doesn't.
- README, `site/manual.html` and CHANGELOG describe both, and `docs/skill-evals.md` gets an eval.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: `sj-orchestrate` turns on Remote Control at start and sends spec approval to the user.

## Impact

- `skills/sj-orchestrate/SKILL.md` and `feature-brief.md`, with their synced and installed copies.
- Skill text tests only: no CLI change and no new dependency.
