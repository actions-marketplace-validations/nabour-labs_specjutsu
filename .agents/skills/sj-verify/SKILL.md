---
name: sj-verify
description: Use when about to say work is done, fixed or passing, when committing a finished task, when a subagent reports success, and before opening a PR. Runs sj verify and treats every problem line as not done.
---

# Verify before claiming done

"Done" is a checked fact. Before any sentence that says or implies work is done, fixed,
passing or ready, answer three questions:

- **What proves it?** For a change: `sj verify`. For a bug: its scenario test. If nothing
  you can run proves it, say what you checked and that it isn't proven.
- **Did it run after my last edit, here?** Otherwise run it again. On an unchanged tree
  `sj verify` reuses passing runs and says so with an `info    cached` line, so a repeat is
  cheap; `--fresh` runs everything.
- **Does the output say exactly what I'm claiming?** Read the summary, every problem line
  and the exit code. Claim no more than it says.

## Run and judge

```bash
sj verify            # every open change; or: sj verify <change>
```

- **`verify: ok`** is the only result that means done.
- **Any problem line means not done.** Every problem line prints a `fix:` line under it:
  follow it, or tell the user exactly which lines remain and why. Don't open a PR.
- **`unproven` for a scenario whose behaviour didn't change** (often one reworded under
  MODIFIED) can't honestly fail first: mark it `[keep]` in the delta spec. Never fake a red
  run, and don't use an exemption for it.
- **`verify: ok` is not the request met.** Read the scenarios once more: the change does
  what they say, and nothing they don't.

## Subagents and other sessions

A subagent's report is not evidence. "DONE, all tests pass" is a claim. Look at its diff
(`git diff <base>..HEAD`), run `sj verify <change>` yourself, then report with your own
evidence: the summary line and every problem line.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "It should work now." | Run it. |
| "The subagent said it passes." | Check the diff, run `sj verify`. |
| "It's a one-line change." | One-line changes break builds too. |

## Red flags

Stop and run `sj verify` if you're about to write "done", "fixed" or "ready" with no output
from this turn, commit or open a PR with no verify since the last edit, report only the
lines that passed, or call a problem line "just the gate being strict".
<!-- specjutsu:generated 4cbf7161358e7cd8 -->
