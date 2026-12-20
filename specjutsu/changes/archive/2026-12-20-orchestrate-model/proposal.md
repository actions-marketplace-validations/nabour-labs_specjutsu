## Why

`sj-orchestrate` runs on whatever model the session it is started in uses. `[models]` sets a model
for each stage of the chain, but the orchestrator belongs to no stage and `[orchestrate]` has no
model key, so a project cannot say which model its batches run on. The orchestrator wakes for every
feature message and re-reads the whole conversation each time, so its model is paid for on every
event, while most of its work is procedure: record a status, compare file lists, run the merge gate.

A `model:` line in the skill's frontmatter would not do it. Claude Code applies a skill's model only
to the turn the user runs it in, and every later wake of the orchestrator is a new turn. The setting
has to be applied to the session itself. Sessions the orchestrator starts also inherit its model and
effort, and the app does not start one on a higher model, so a cheaper orchestrator would lower the
model every feature session plans on unless the features get a setting of their own.

## What Changes

- `[orchestrate]` in `specjutsu.toml` takes four new keys: `model` and `effort` for the
  orchestrator's own session, `feature_model` and `feature_effort` for the feature sessions it
  starts. A model is a model name or alias, checked like `[models]`; an effort is `low`, `medium`,
  `high`, `xhigh` or `max`. Absent, nothing changes: the orchestrator runs on the session's model
  and features inherit it.
- `sj-orchestrate` gets a reference `model.md`, read at start when any of the four keys is set.
  Once, at start, the orchestrator compares its session's model and effort with `model` and
  `effort` and switches its own session with the desktop app's `set_session_model` and
  `set_session_effort`; the app asks the user to confirm. A no or a refusal is reported in one line
  and the batch goes on.
- With `feature_model` or `feature_effort` set, a feature session starts "on go": it sends
  `STATUS <feature> started` and ends its turn, the orchestrator sets its model and effort and
  sends go, and the chain starts on the next turn. A model change applies only from a session's
  next turn, so without the wait the whole chain would run on the inherited model.
- `sj init` and `sj adopt` end `specjutsu.toml` with a commented `[orchestrate]` block after the
  commented `[models]` set: `usage = true`, `model = "claude-opus-5-5"`, `effort = "medium"`,
  `feature_model = "claude-fable-5-2"`, `feature_effort = "high"`.
- This repository's own `specjutsu.toml` gets the same block, commented. A live table has to wait:
  the released `sj` (0.7.1) that runs this repository's hooks does not know `[orchestrate]` and
  would fail on every command.
- README, `site/manual.html` and CHANGELOG describe the keys, the switch and the wait for go.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config`: the four keys in `[orchestrate]`, and the commented `[orchestrate]` block `sj init` and
  `sj adopt` write.
- `skills`: `sj-orchestrate` applies the configured models to its own session and to the feature
  sessions.

## Impact

- `crates/sj-core/src/config.rs`: `Orchestrate` gains four fields and their checks; the config
  `sj init` and `sj adopt` write gains the commented block.
- `crates/sj-adapters/src/stages.rs`: the model-name and effort checks become usable from
  `sj-core`.
- `crates/sj-adapters/assets/skills/sj-orchestrate/`: new `model.md`, a pointer in `SKILL.md`'s
  start step, a start line in `feature-brief.md`. `crates/sj-adapters/src/claude.rs` installs
  `model.md`. The copies under `skills/` and `.claude/skills/` follow.
- An older `sj` refuses a `specjutsu.toml` with the new keys, as it does any unknown key.
- No new dependency. `sj` still calls no model: the switch is made by the agent through the
  desktop app's session tools.
