## Context

`sj-adapters` generates the skills and has no access to `sj-core`'s config, while `sj-core`
depends on `sj-adapters`. Generated files carry a hash marker so `sj update` can tell an
unedited file from a hand-edited one.

## Goals / Non-Goals

**Goals:**
- One place, `specjutsu.toml`, sets the model and effort per stage, and `sj update` keeps the
  generated skills and agents in step with it.
- A stage left out behaves exactly as today.
- Review can move from per task to the end, never off.

**Non-Goals:**
- Per-agent models for tools other than Claude Code. Codex, Gemini CLI, Cursor and the others
  get the same skills without model fields; their subagent formats differ and change often.
- Changing the gate, the ledger or `sj audit`.

## Decisions

1. **The stage types live in `sj-adapters`** (`stages` module: `Stage`, `StageModel`,
   `Stages`, `Review`, and the validation). `sj-core` parses `[models]` and `[review]` through
   it and keeps the result in `Config::stages`; `agents::plan` takes `&Stages`. Alternative:
   let the adapters read `specjutsu.toml` themselves; rejected, since two parsers would drift.
2. **Agents are always written for Claude Code**, with `model: inherit` for a stage left out,
   so `sj-apply` can always dispatch by name. Skills get `model:`/`effort:` only for a
   configured stage, so a project without `[models]` gets byte-identical skills.
3. **Explore is a skill-only stage.** Exploring and proposing talk with the user in the main
   session, so there is no `sj-explore` agent; the model goes on the `sj-explore`,
   `sj-propose` and `sj-clarify` skills. Claude Code applies a skill's `model` when the user
   runs it as `/sj-explore`; when the agent loads a skill itself the session keeps its model.
   The docs say so.
4. **Stage to skills:** explore → sj-explore, sj-propose, sj-clarify; review → sj-review;
   finish → sj-verify, sj-finish. `tests` and `implement` are agent-only. `sj-apply`,
   `sj-debug`, `sj-principles` and `sj-onboard` get no model.
5. **Review settings reach the controller through `sj next`.** The skills are static and
   shared by every tool; `sj next` is read before each task anyway. The line is
   `review: <parts>` with parts from `plan`, `per-task`, `final` and `<N> rounds`.
6. **No review at all is a config error** in `Config::parse`, so `sj update` and every other
   command refuse it with the same message.
7. **Model names are checked** against `^[A-Za-z0-9][A-Za-z0-9._:\[\]-]*$` so a value can't
   break the frontmatter; effort is one of `low`, `medium`, `high`, `xhigh`, `max`.

## Risks / Trade-offs

- [The `.claude/skills` and `.agents/skills` copies of a configured skill now differ] →
  only in the two frontmatter lines; the rest stays identical.
- [`per_task = false` lets a weak implementer drift across tasks] → the docs recommend
  per-task review with a cheaper implementer; `DONE_WITH_CONCERNS` and no-scenario tasks that
  edit source are always reviewed; the gate still proves red-on-base for every scenario.
