## Why

A retro run with an `sj` older than 0.8.0 can't read the change's token use, and `sj-retro` doesn't
say what to do then. In the retro for `reviewers-allow-dropped-then`, `sj usage <change> --json`
failed with `unrecognized subcommand 'usage'` on the installed `sj 0.7.1 (9656a5d)`
(`specjutsu/changes/archive/2026-12-21-reviewers-allow-dropped-then/retro.md`).

**Root cause:** the `sj usage` item under `## Read the evidence` in `skills/sj-retro/SKILL.md`
gives one fallback, "When `sj usage` finds no session, go on without usage". It assumes the command
exists and runs. A skill can be newer than the installed `sj`, and nothing in the item covers a
missing or failing command, or says which release has it. `sj usage` first shipped in 0.8.0: the
`v0.7.1` and `v0.7.2` tags have no `sj usage` code, `v0.8.0` does, and the changelog lists it under
0.8.0. (The `sj 0.7.2` in the report was a build of unreleased `main`.)

**Why the tests missed it:** SKILL-110 only checks the no-session fallback.

Kind: bug

Size: small

## Current Behaviour

- `sj-retro/SKILL.md` says to go on without usage only when `sj usage` finds no session. For
  `unrecognized subcommand 'usage'` it says nothing.

## Expected Behaviour

- `sj-retro/SKILL.md` says to go on without usage also when `sj usage` is missing or fails, and
  that the command was added in sj 0.8.0.

## Unchanged Behaviour

- When `sj usage` finds no session, the retro goes on without usage.

## Impact

`skills/sj-retro/SKILL.md` and its copies under `crates/sj-adapters/assets/skills/`,
`.claude/skills/` and `.agents/skills/`; tests in `crates/sj-adapters/tests/skills.rs`;
`CHANGELOG.md`. `README.md` already says the retro goes on without usage, so it stays as it is.
