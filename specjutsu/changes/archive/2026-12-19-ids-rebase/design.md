## Context

New IDs are the highest number in use plus one (IDS-006), so two branches cut from the same
`main` take the same ID. The gate already catches the clash and names the next free ID
(`gate::id_clashes`, `gate::head_duplicates`, `gate::renumber_fix`, GATE-099..103), and
`sj verify` reports it (LOOP-108). The archived `gate-id-clash` change left renumbering out
on purpose ("Non-Goals: Renumbering automatically"). This change adds it.

An ID lives in four places on a branch: the scenario heading in the open change's delta spec,
the change's `tasks.md`, the tests that link to it (by `// spec:` comment, by test name, by
JS/TS title or Python marker, per the trace rules), and the local ledger's records.

## Goals / Non-Goals

**Goals:**
- One command that clears every `id-taken` and `duplicate-id` the gate would report.
- Keep the red-before-green proof the branch already earned.
- sj-finish runs it before the clash reaches CI.

**Non-Goals:**
- Preventing the clash. Every way to prevent it costs more than fixing it (see Decisions).
- Renumbering a scenario that is already archived into `specs/`: refused, by hand.
- Changing the verify skill: it already follows the fix line, which now names the command.
- Committing. The command writes files; the agent or the user commits.

## Decisions

- **Keep sequential IDs and fix the clash.** Rejected: hashed or random IDs (unreadable, and
  tests carry the ID in their name), a number range per branch (gaps, and the range must be
  coordinated anyway), reserving IDs on a shared branch or server (needs the network and
  every agent's cooperation; the gate-id-clash design already ruled out reserving at
  `sj spec new`).
- **Renumber the branch's side, never the base's.** The base branch is shared and already
  merged; its IDs may be in other branches' tests. The branch's side is the scenario whose
  text the base tip doesn't have, which works both before and after the branch merges the
  base. Rejected: renumbering whichever scenario is newer (needs history, and could rewrite
  `main`'s IDs).
- **Reuse the gate's clash rules.** Move `id_clashes`, `head_duplicates` and the next-free
  count into `ids` (or a module both use), so the gate and the rebase can't disagree.
  Rejected: a second implementation. The next-free count is shared across all clashes so
  that several clashes get distinct numbers; today's `renumber_fix` gives every clash of a
  prefix the same suggestion.
- **Rewrite only links the trace matcher reports.** For tests, rewrite the `spec:` comment or
  the ID in the test's name, only in tests that link to the old ID at head and do not link to
  it at the base tip. Rejected: a text search-and-replace of the old ID, which would also hit
  the base's tests after a merge and any prose that mentions the ID.
- **A range in tasks.md is split, not widened.** `MATH-002..004` with `MATH-002` renumbered
  to `MATH-005` becomes `MATH-005, MATH-003..004`. Rejected: refusing ranges (common in
  tasks.md) and rewriting to `MATH-003..005` (claims an ID the task may not prove).
- **The ledger gets a `renumbered` record; nothing is rewritten.** The ledger is append-only
  and its reader already tolerates damage. A `renumbered` record names old ID, new ID and the
  moved test paths; the reader maps earlier records of those tests. Rejected: rewriting old
  records (breaks append-only, and a crash mid-rewrite loses history), and requiring a new
  red run (the code is written, so the test can't fail honestly any more).
- **Exit codes follow `sj ids`.** 0 when done or nothing to do, 1 for a dry run that found
  clashes (like `sj ids` without `--write`), 2 for refusals.
- **Refuse before anything is written.** An unknown base, a git merge, rebase or cherry-pick in progress (its
  scenarios would look like the branch's own, so main's would be renumbered), and a clash whose
  branch side is already in `specs/` exit 2 with no file or ledger line written. Rejected:
  detecting the merge's side by commit, which a half-resolved tree can't answer.
- **MODIFIED copies keep their ID; new scenarios under a MODIFIED requirement don't.** A copy is
  matched by capability, requirement and scenario name (RENAMED followed) against `specs/` at
  head or at the tip of `<ref>`; everything else in an open change is the branch's own.
  Rejected: matching against the merge-base, which misses scenarios the base archived after the
  fork.
- **For a duplicate, the copy the tip lacks moves.** After merging a base whose open change has
  the same ID, the gate may name the base's copy second; the rebase moves whichever copy's text
  the tip of `<ref>` doesn't have, and the second only when both are the branch's.
- **A shared link line is left and named.** When a base-linked test reads the same line (a JS
  `describe` title, a Python class marker), rewriting it would move the base's test, so the line
  is kept and printed as `not renumbered: <file>:<line> <test>` for a hand fix.
- **The ledger matches moved tests by file and name.** Two files may hold a test of the same
  name; matching by name alone would carry the base's test's records to the new ID. A cargo
  record (`mult::math_002_multiplies`) carries a module path, not a file, so a `::<name>` suffix
  still matches when its prefix isn't another test file. A record holding only the bare name
  can't tell two files apart, so same-named tests in two files both carry over; traced runs
  always record a path or module, so only hand-written or older records hit this.
  The module-path match isn't tied to the moved file either (cargo names carry no file), so a
  same-named test in another Rust module linked to the same old ID would carry over too; test
  names come from scenario titles, so that takes two scenarios with the same title.
- **sj-finish rebases before merging the default branch.** Before the merge, every branch
  test linked to the old ID is the branch's own, and the renumber commit lands on the branch
  first; the merge then has no duplicate. The command still handles the after-merge state
  (IDS-031, IDS-032) for PR fixes.

- **Agents learn the command from the fix line.** The gate's `id-taken` / `duplicate-id` fix
  line, which `sj verify` prints too, names `sj ids rebase --base <base>`, and the CLAUDE.md
  and AGENTS.md blocks mention it. Rejected: a paragraph in the sj-verify skill, which by
  SKILL-037 leaves fixes to the printed `fix:` line. LOOP-108 checks only that the fix line
  starts with `renumber MATH-002 to MATH-003`, so it keeps passing unchanged.

## Risks / Trade-offs

- A test name rewrite changes a function name another file calls. Rare for test functions;
  the test run after the rebase catches it.
- `sj ids rebase <capability>` and the `rebase` subcommand share the positional slot, as
  `sj ids prefixes` already does; a capability named `rebase` needs a path target.
- The renumber is local: a branch that pushed before rebasing gets the clash in CI first,
  then the subagent's PR fix runs the rebase.
- Files are written one by one, then the ledger. A write failing midway leaves a partial
  renumber with no ledger record; `git checkout` restores it.
