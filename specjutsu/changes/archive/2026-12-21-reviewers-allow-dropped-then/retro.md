# Retro: reviewers-allow-dropped-then

PR #224, merged as 3cdc431b. One task, one scenario (SKILL-133): red at the first try, green
at the first try, `APPROVED` in review round 1 with one nit about a line that was already
too long. CI passed on all 7 checks.

Tokens (`sj usage`): main 8.66M, sj-implement 0.69M, sj-tests 0.27M, sj-review 0.15M. No
`[models]` change is proposed: every subagent finished in one pass.

## Applied

1. The change was archived in a follow-up commit (`chore: archive reviewers-allow-dropped-then`).
   It had merged unarchived: `specjutsu/changes/reviewers-allow-dropped-then` was still open on
   `main` at 3cdc431b, while #223 carried its own `chore: archive allow-dropped-then`.

## Approved, waiting

2. Uncomment `[overlap]` `shared = ["CHANGELOG.md"]` in `specjutsu.toml`. Evidence: the branch
   took two CHANGELOG.md merge conflicts (30c9e3bd, 9135c4ae) from parallel changes. It waits
   for the installed `sj` to reach 0.7.2: 0.7.1 (Homebrew) fails with
   `TOML parse error at line 27` on the table.

## Issue-ready reports

Each is filed upstream only on the user's yes.

### A change can merge unarchived with every check green

- **What happened:** #224 merged with all tasks done and its change still under
  `specjutsu/changes/`. `sj verify` said `verify: ok`, `sj gate --base main` passed, and all 7
  CI checks passed (`adapters`, `gate`, `lint`, `test` ×3, `trace`).
- **Evidence:** `git ls-tree origin/main specjutsu/changes/` at 3cdc431b lists
  `reviewers-allow-dropped-then`. The fix is 5ad7951f.
- **Suggested change:** have `sj verify` (or the gate) report a change whose tasks are all done
  but that isn't archived, with a `fix:` line naming `sj spec archive <change>`. Or have
  `sj-apply`'s last step hand off to `sj-finish`, which archives.

### sj-implement reports DONE while its background work still runs

- **What happened:** the `sj-implement` subagent sent its `DONE` report about 400 s in, then
  stayed "waiting on its own background work" until about 1,223 s. Nothing changed in the work
  tree after the report.
- **Evidence:** the task notifications for the implement subagent in the building session
  (44bcc572), at about 399 s, 923 s, 1,222 s and 1,223 s.
- **Suggested change:** in `implementer-prompt.md` (and `single-prompt.md`), say to wait for or
  stop every background run before reporting, as `sj test`'s rule already says for itself.

### sj-retro has no fallback when `sj usage` doesn't exist

- **What happened:** `sj usage <change> --json` failed with `unrecognized subcommand 'usage'`
  on the installed sj 0.7.1. The skill only covers `sj usage` finding no session.
- **Evidence:** `sj --version` printed `sj 0.7.1 (9656a5d)`; the repo build, `sj 0.7.2`, has the
  subcommand.
- **Suggested change:** say in `sj-retro` to go on without usage when `sj usage` is missing or
  fails, as it does when no session is found, and name the version that added it.
