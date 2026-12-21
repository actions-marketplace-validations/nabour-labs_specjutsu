## Why

An `sj-implement` subagent can send its `DONE` report while background work it started is still
running. On PR #224 it reported about 400 s in, then stayed "waiting on its own background work"
until about 1,223 s, though nothing in the work tree changed after the report
(`specjutsu/changes/archive/2026-12-21-reviewers-allow-dropped-then/retro.md`; task notifications
at about 399 s, 923 s, 1,222 s and 1,223 s).

That subagent's transcript shows what was left. Its `sj test --affected` run had finished before
the report. Two `Monitor` watches had not: a `sleep 600` timer, and a loop on
`pgrep -f "sj test --affected"` that matched its own command line and so never ended by itself.

**Root cause:** the brief never links reporting to background work. In
`skills/sj-apply/implementer-prompt.md` and `single-prompt.md`, `## Rules` says to wait for a
background run only for `sj test`, and `## Report` says what to send but not what must have ended
first. The agent definitions (`sj-implement.md`, `sj-single.md`) only say not to wait with
`sleep`. So a subagent that leaves a watch, a timer or another command running follows every line
of its prompt when it reports.

**Why the tests missed it:** SKILL-055 only checks the `sj test` rule.

Kind: bug

Size: small

## Current Behaviour

- `implementer-prompt.md` and `single-prompt.md` tell the subagent to wait for a background
  `sj test` run, and say nothing about any other background run, watch or timer before the report.

## Expected Behaviour

- Both prompts say that, before sending the report, the subagent waits for or stops every
  background run, watch and timer it started, not only `sj test` runs.

`test-writer-prompt.md` has the same gap but is left out: the evidence and the requested fix cover
only the two prompts that write code. It is noted as a possible follow-up.

## Clarifications

- Should the rule name watches and timers? → Yes: "every background run, watch and timer".

## Unchanged Behaviour

- The three prompts' rule for `sj test` itself: when a run moves to the background, wait for it
  and read its output.

## Impact

`skills/sj-apply/` and its copies under `crates/sj-adapters/assets/skills/`, `.claude/skills/` and
`.agents/skills/`; tests in `crates/sj-adapters/tests/skills.rs`; `README.md`; `CHANGELOG.md`.
