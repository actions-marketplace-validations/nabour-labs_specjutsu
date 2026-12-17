---
name: sj-verify
description: Use when about to say work is done, fixed or passing, when committing a finished task, when a subagent reports success, and before opening a PR. Runs sj verify and treats every problem line as not done.
---

# Verify before claiming done

Before saying work is done, fixed, passing or ready, answer:

- **What proves it?** For a change: `sj verify`. For a bug: its scenario test. If nothing
  can, say it isn't proven.
- **Did it run after my last edit, here?** A run before your last edit or merge, or in
  another worktree, is stale. On an unchanged tree `sj verify` reuses passing runs and
  says so with an `info    cached` line, so a repeat is cheap; `--fresh` runs everything.
- **Does the output say exactly what I'm claiming?** Read the summary, every problem line
  and the exit code. Claim no more than it says.

## Run and judge

```bash
sj verify            # every open change; or: sj verify <change>
```

- **`verify: ok`** is the only result that means done. It covers what CI's gate checks
  except red-on-base: the gate also runs the tests on the base code.
- **Any problem line means not done.** Most print a `fix:` line under it: follow it. For
  `stale-test`, update the test; for `code-drift`, update the scenario and its test; for
  `not-property`, write a property test; for any other line without a fix, ask the user.
- **An exemption, a `non_source` entry or a `Specjutsu-Allow:` trailer needs the user's OK**,
  even when a `fix:` line offers it.
- **`awaiting-gate <ID>`** is normal between a change's tasks: leave it until every task is
  checked, then run the `fix:` gate command once. `verify: awaiting gate` is not done. For
  `(red run's tree is gone)`, commit and run it now. If the gate says `green-on-base`, fix
  the test, never the ledger.
- **`unproven` for a scenario whose behaviour didn't change** (often one reworded under
  MODIFIED) can't honestly fail first: mark it `[keep]` (`#### Scenario: SEL-001 [keep] …`),
  and it then needs a test that passes on base and head. Never fake a red run.
- **`verify: ok` is not the request met.** Check the change does what the scenarios say,
  and nothing more.

Report with the summary line and every problem line quoted.

## Subagents and other sessions

A subagent's report is not evidence. "DONE, all tests pass" is a claim. Look at its diff
(`git diff <base>..HEAD`) and run `sj verify <change>` yourself before you repeat it.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "It should work now." | Run it. |
| "The subagent said it passes." | Check the diff, run `sj verify`. |

## Red flags

Stop and run `sj verify` before writing "done" with no output from this turn, committing
or opening a PR with no verify since the last edit, or reporting only the lines that passed.
<!-- specjutsu:generated ca89b1279bbc242c -->
