## Context

`Stages::model(stage)` returns the stage's `[models]` entry, or an empty `StageModel` when the
stage is left out. The Claude Code adapter turns an empty model into `model: inherit` on the
agent and no lines on the skill. `Stage::recommended()` holds the balanced set, used only to
write the commented block in `sj init` and `sj adopt`.

## Goals / Non-Goals

**Goals:**
- A stage left out of `[models]` runs on its balanced model and effort.
- A way to still run a stage on the session's model.

**Non-Goals:**
- `[orchestrate]` keeps its current defaults (unset means the session's model). It is not a
  stage, and it switches live sessions, which needs the user's confirmation.
- The Quality and Budget sets stay documentation; there is no `preset = "..."` key.

## Decisions

- **The default lives in `Stages::model`.** Every reader (both adapter paths, tests, any later
  caller) gets the same answer. Rejected: filling it in only in the adapter, which would leave
  `Config` saying "no model" for a stage that runs on Opus.
- **A listed stage uses only what it lists.** `implement = { model = "haiku" }` gets no effort
  line, as now, and `explore = {}` runs on the session's model. Rejected: filling a listed
  stage's missing field from the balanced set. A Haiku implementer would silently get the
  balanced effort, and a listed stage would mean something different from what it says.
- **`model = "inherit"` is the explicit opt-out.** It is already a valid model name, and
  Claude Code agents take `model: inherit`. The skill copy omits the `model:` line for it,
  since a skill's model line names a model. Rejected: a separate `inherit = true` key, which
  would be a second way to say the same thing.
- **The init block stays commented.** It now documents the defaults in effect, so the file
  keeps working the same whether or not you uncomment it, and a later change to the defaults
  reaches projects that never touched it. Rejected: writing it uncommented, which would pin
  today's models in every new project.

## Risks / Trade-offs

- [A project without `[models]` changes cost and behaviour on its next `sj update`] → marked
  **BREAKING** in the changelog, with `model = "inherit"` as the way back.
- [The balanced model IDs go stale when new models ship] → the default changes in one place,
  `Stage::recommended()`, and projects that never set `[models]` follow it on upgrade.
