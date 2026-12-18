## Context

`task_commits` in `brief.rs` chooses a review's commits. With `--since` it keeps all of
`<since>..HEAD`; without, it keeps those since the merge-base whose subject names one of the
task's IDs.

## Goals / Non-Goals

- Goal: a brief's commits and `<BASE>` are the task's own.
- Non-goal: a new flag, or proving which task a commit with no ID belongs to.

## Decisions

- **Exclude `spec`, not allow `test|feat|fix`.** Task work also commits as `refactor`,
  `style` and `docs`; an allowlist would drop those from review. Rejected: the allowlist.
- **With `--since`, drop only commits that name IDs none of which is the task's.** A fix
  that names no ID stays in and is reviewed, so a badly named fix is over-included, never
  hidden. Rejected: keeping only commits that name the task's ID, which hides unnamed fixes.
- **The prompts change with the filter.** The re-review prompt ran `git diff <BASE>..<HEAD>`,
  which ignores the commit list; it reads `git show <commits>` like the task reviewer's.
  `fix(<ID>)` commits are ignored by the gate's red-before-green history check, so asking
  for them costs nothing there.

- **With `--since`, `<BASE>` is the `--since` commit.** The first kept commit's parent may be
  a sibling's commit that was left out; `<since>` is the state the re-review starts from.

## Risks / Trade-offs

- A no-scenario task has no ID to name: its fix commits stay in by the rule above.
- A fix that names only a sibling's ID by mistake is left out of the re-review.
- Any `[A-Z][A-Z0-9]*-[0-9]+` token in a subject counts as an ID (`task_ids`), so a fix
  that names no scenario but says `UTF-8` or `SHA-256` is left out of a re-review. A fix that
  names the task's own ID (the `fix(<ID>)` the implementer prompt asks for) is kept.
