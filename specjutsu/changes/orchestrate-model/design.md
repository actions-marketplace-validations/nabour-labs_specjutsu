## Context

`sj-orchestrate` is a Claude-only skill the user runs in a desktop-app session. It has no
`[models]` stage and `[orchestrate]` (change `orchestrate-settings`) takes only `usage`,
`token_budget`, `backlog` and `issue_label`, so the orchestrator runs on the session's model.

Three facts about Claude Code and the desktop app shape the design:

- A skill's `model:` frontmatter applies to the turn the user runs the skill in. The orchestrator
  wakes for every feature message, each a new turn, on the session's model.
- The app's `set_session_model` and `set_session_effort` change a session's model and effort,
  this session's own with `self`. The app asks the user to confirm a change to this session, and
  one to a started session when the model is more expensive. A change applies from the session's
  next turn.
- `start_session` starts a session on the caller's model and effort, or a cheaper one, never a
  higher one.

## Goals / Non-Goals

**Goals:** a project can set the orchestrator's model and effort in `specjutsu.toml`; the setting
holds for every wake of a batch; a cheaper orchestrator does not lower the model feature sessions
plan on; `sj init` and `sj adopt` show the recommended values.

**Non-Goals:** a default applied when the keys are absent (the session's model stays the default);
changing the model of the `sj-*` subagents, which `[models]` already sets; a live `[orchestrate]`
table in this repository's own `specjutsu.toml`.

## Decisions

- **Keys in `[orchestrate]`, not a sixth `[models]` stage.** `[models]` values are written into
  frontmatter by `sj update`, and frontmatter lasts one turn. `[orchestrate]` is already read by
  the skill at start, which is when the switch has to happen. Rejected: `orchestrate = { model,
  effort }` in `[models]`, which would look like the other stages and work only for the first turn.
- **The orchestrator switches its own session; it does not only warn.** The user chose this. The
  app asks them to confirm, so the switch is never silent. Rejected: a warning that leaves the user
  to change the model picker by hand at every batch.
- **Once, at start.** The orchestrator does not check again on later wakes: a model the user picks
  during a batch is theirs, and a check on every wake would fight it.
- **A refused switch is reported, not fatal.** The app refuses when a schedule or a remote
  coordinator started the session, or when the id is not one its picker offers. The batch still
  runs; the user is told which model it runs on.
- **`feature_model` and `feature_effort`, set when the feature reports `started`.**
  `start_session` cannot start a session above the orchestrator's model, so the orchestrator
  raises it afterwards with `set_session_model`. It does so when the feature's `STATUS <feature>
  started` arrives and sends go only then: go that lands in the feature's first turn would start
  the chain on the old model, and a session the user started from a card is first known from that
  message. Rejected: accepting the cap, which would run `sj-explore`, `sj-propose` and
  `sj-clarify` in every feature on the orchestrator's cheaper model.
- **A feature started "on go" ends its first turn at once.** A model change applies from the next
  turn, and a feature's first turn would otherwise run the whole chain. The brief gets one start
  line the orchestrator fills with `now` or `on go`; on go, the feature sends `STATUS <feature>
  started` and waits. Rejected: every feature always waiting for go, which adds a round trip to
  batches that set no feature model and changes `SKILL.md`, already near its size limit.
- **The steps live in `model.md`.** `SKILL.md`'s body is about 80 bytes under the 6000-byte limit,
  so it gets only a pointer in the start step, like `usage.md`.
- **Flat keys, checked like `[models]`.** `model` uses the same name check as a `[models]` stage
  and `effort` the same five values, with errors in the `orchestrate.<key> must be …, got …` shape
  the table already uses. Rejected: `orchestrator = { model, effort }` sub-tables, a second shape
  inside one table.
- **The template suggests `usage = true`, Opus 5.5 medium for the orchestrator and Fable 5.2 high
  for features.** The orchestrator's work is mostly procedure, but its mistakes are outward (a
  merge, a deleted branch), so not the cheapest tier. Features get the `explore` stage's
  recommendation, since that is what runs in their main thread. The block is commented out, so a
  new project behaves as before until it removes the `# `.
- **This repository's `specjutsu.toml` gets the block commented, not live.** The released `sj`
  0.7.1 on this machine's PATH runs the edit hook and `sj verify`, and it rejects `[orchestrate]`
  as an unknown field. A live table would fail every `sj` command here until a release with
  `[orchestrate]` is installed.

## Risks / Trade-offs

- [The app's tool names or rules change] -> `model.md` names the tools and tells the orchestrator
  to carry on when a switch is refused, so a batch never depends on the switch working.
- [A model id in `specjutsu.toml` is not one the app's picker offers] -> the app refuses it, and a
  refusal is reported in one line while the batch carries on; the user corrects the id. The
  orchestrator does not pick another id by itself. sj checks only that the value is shaped like a
  model name.
- [One confirmation per feature when `feature_model` is higher than the orchestrator's] -> the
  price of not capping features; a project that minds leaves `feature_model` unset.
- [A feature session ignores "on go" and starts the chain] -> the change still lands from its
  next turn; only the first turn runs on the inherited model.
- [The app refuses or cannot ask about a switch made on a turn a feature's message started] ->
  not verified: the tool descriptions say the app asks the user before a more expensive model and
  name no such limit, but `start_session` is refused on such turns. If it is refused, each feature
  runs on the orchestrator's model after a one-line report; the batch still runs.
- [A second go after a resume] -> the batch record shows `started` until `proposed`, so a resume
  in that window sets the model again and sends a feature already working a second go. Harmless;
  recording "go sent" would remove it.
- [Other open branches also edit `sj-orchestrate`] -> `orchestrate-intake` and
  `orchestrate-followups` touch the same skill files; whichever merges second resolves the
  conflict and re-checks the size limit.
