## Context

The CLAUDE.md block (988 bytes) lists skills without order; the AGENTS.md block (872 bytes)
must not name skills (ADAPT-015's requirement). `[models]` exists (CONF-058..063) and only
reaches Claude Code files, but `Config::to_toml`, used by `sj init` and `sj adopt`, never
writes it.

## Goals / Non-Goals

**Goals:** an agent reading either block knows the chain's order; a new `specjutsu.toml`
shows the recommended per-stage models.

**Non-Goals:** changing which model any stage runs on by default; rewriting existing
projects' `specjutsu.toml`; a `--models` flag on init.

## Decisions

- **Commented out, not active** (decided with the user). Active IDs would pin model versions
  that age or that some plans lack, and would change behaviour on init. Rejected: active, and
  active only with `--agents claude` (a branch on a flag for little gain).
- **The recommended set lives in `stages.rs`** next to `Stage::ALL`, as a
  `Stage::recommended()` (model, effort) pair, and `to_toml` renders it. One source for code,
  and CONF-073 proves it parses. `sj migrate` writes its config through the same adopt
  path, so it gets the block too, as intended. Rejected: a literal string in `to_toml` (could drift from the
  validator unnoticed).
- **The CLAUDE.md `Lifecycle:` and side-skill lines replace the `Skills:` list**, which they
  cover entirely. Keeping both would push the block over 1,200 bytes.
- **The AGENTS.md line uses stage words**, not skill names, to keep its no-skills rule.

## Risks / Trade-offs

- [The block nears 1,200 bytes] → ADAPT-086 checks the size; wording stays terse.
- [Model IDs in the suggestion age] → they are comments; README "Recommended models" is
  updated alongside them when they change.
