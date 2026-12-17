## Context

`sj-apply`'s controller builds every subagent prompt by hand from a prompt file and the
`sj next` output, and for reviewers works out the task's commits. `sj next` already has the
task, its scenarios, the spec root and the merge-base.

## Goals / Non-Goals

**Goals:** one command per dispatch prints the whole brief; subagents need nothing else.

**Non-Goals:** changing what the prompts ask for; agents other than the four `sj-apply`
stages; the gate-once and pairing items (a later change).

## Decisions

- **The prompt files stay the single source.** The rules could move into the Claude Code
  agent definitions instead, but only Claude Code has those: Codex, Gemini CLI and
  Antigravity dispatch a general subagent with the prompt. The brief carries the prompt, and
  the agent definitions shrink to pointers.
- **The project's copy wins** (`.claude/skills/sj-apply/`, then `.agents/skills/sj-apply/`,
  then built in), so a hand-edited prompt that `sj update` keeps is the one used.
- **Text after the first `---` line** is the prompt; the part above tells the controller how
  to use it and is left out.
- **The task's commits are found by ID in the subject** (`(AUTO-007)` in `test(AUTO-007): red`),
  which picks a `[P]` task's commits out of a batch. A task with no scenario has no ID in its
  commits, and a re-review needs only the fix commits, so both take `--since`.
- **Placeholders are plain text replacements** of the listed fields only. Generic `<ID>` in the
  instructions stays, as the `sj next` output in the brief names the IDs.
- **A re-review's findings are appended by the controller** after the brief's last line, since
  `sj` never sees them.

## Risks / Trade-offs

- [A commit subject naming another task's ID too] → it shows in both reviews; the reviewer
  sees it in scope and can flag it. `--since` overrides.
- [A re-review of a `[P]` task] → `--since` takes every commit after it, so a sibling task's
  commits can fall in the range. The re-review prompt tells the reviewer to leave out commits
  whose subject names only another task's IDs; filtering by ID would need fix commits to name
  the ID, which nothing enforces.
- [A `spec(...)` commit whose subject names the task's ID] → it counts as the task's commit and
  can move `<BASE>` earlier; the reviewer sees a spec edit in scope.
- [A prompt with no `---` line] → the whole file is printed.
