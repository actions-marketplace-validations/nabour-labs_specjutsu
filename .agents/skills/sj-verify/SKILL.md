---
name: sj-verify
description: Use when about to say work is done, fixed or passing, when committing a finished task, when a subagent reports success, and before opening a PR. Runs sj verify and treats every problem line as not done.
---

# Verify before claiming done

"Done" is a checked fact, not a feeling. A claim without fresh evidence is a guess, even
when it turns out to be right.

## The gate

Any sentence that says or implies work is done, fixed, passing or ready ("should work
now", "looks good", a thumbs-up) has to answer three questions first:

- **What proves it?** For a change: `sj verify`. For "the bug is fixed": the bug's
  scenario test. For "it builds": the build. If nothing you can run proves it, say what
  you checked instead and that it isn't proven.
- **Did it run after my last edit, here?** A run before your last edit, before a merge, or
  in another worktree is stale. Run it again.
- **Does the output say exactly what I'm claiming?** Read the summary, every problem line
  and the exit code. If it says less, claim less, and quote what it does say.

Then make the claim, with the evidence quoted next to it.

## 1. Run it

```bash
sj verify            # every open change; or: sj verify <change>
```

It runs the change's scenario tests and records them, then reports what CI's gate would
fail on, except red-on-base:

| Line | Meaning | What to do |
| --- | --- | --- |
| `untested <ID>` | no test is linked to the scenario | write the test (`sj-apply`) |
| `failing <test>  <ID>` | the test fails now | fix it, or `sj-debug` if unexpected |
| `build-failed <ID>` | the tests don't compile | fix the build |
| `unproven <ID> (<why>)` | no red run before the green one | see below |
| `orphan <ID> <test>` | a test names an ID no spec defines | fix the ID or add the scenario |
| `uncovered` / `unknown` / `clarify` | `sj spec check` problems | `sj-propose` or `sj-clarify` |
| `archive <change>: <reason>` | `sj spec archive` would refuse the delta | fix the delta (`sj-propose`) |
| `unspecified change: <files>` | source changed with no scenario | add a scenario, or with the user's OK an exemption or a `non_source` entry for files with no behaviour to test |
| audit or drift (`skipped-test`, `code-drift` …) | the gate's too | its `fix:` |

## 2. Judge the result

- **`verify: ok`** is the only result that means done.
- **Any problem line means not done.** Don't call the work complete, don't mark it as
  passing, and don't open a PR. Fix it, or tell the user exactly which lines remain and why.
- **`unproven` locally** can mean the red run was made outside `sj test`, for example by
  plain `cargo test`. CI's red-on-base checks it again. Say so; don't hide it.
- **`fix: run sj gate --base <base> …`** under an `unproven` line means the scenario's
  latest run passed but no red run was recorded. If its behaviour is new, as for a
  scenario added after its code, run that command: the gate runs the test on the base
  code and records the red run, and verify then accepts it. If the gate fails it as
  `green-on-base`, the test doesn't prove the change; fix the test, not the ledger. If the
  behaviour didn't change, mark the scenario `[keep]` instead (below).
- **`unproven <ID> (red only after source changed: <files>)`** means the only red runs came
  after the branch had already changed those source files, so they don't show the test
  fails on the base code. In a change with several tasks this is normal from the second
  task on, and so is a stub written before the test. Commit and run the `fix:` command once:
  the gate runs every scenario's tests on the base code and records their red runs.
  `(red run's tree is gone)` means git no longer has the code of that run: run the gate too.
- **`fix: run sj gate --base <base> to check <IDs> …`** under `unspecified change` means
  those existing scenarios got a test whose red runs came only after the source changed.
  If the test passes on base, the gate links it to behaviour that already existed and the
  source change has no scenario; strengthen the test or add a scenario for the change.
- **`unproven` for a scenario whose behaviour didn't change**, often one reworded in a
  MODIFIED requirement, can't honestly fail first. Mark it `[keep]` in the delta spec
  (`#### Scenario: SEL-001 [keep] …`): it then needs a test that passes on base and head
  instead of a red run. Don't fake a failing run, and don't use an exemption: that's for
  changes with no behaviour to test, and it would drop the check that the behaviour holds.
- **Tests passing is not the requirement met.** `verify: ok` says every scenario has a
  proven test. Read the scenarios once more and check the change does what they say, and
  nothing they don't.

## 3. Subagents and other sessions

A subagent's report is not evidence. "DONE, all tests pass" from an implementer, reviewer
or another session is a claim, made by something that wanted to finish. Before you repeat
it or act on it:

- look at the diff it made (`git diff <base>..HEAD`, or `git log` for its commits),
- run `sj verify <change>` yourself,
- and only then report it, with your own evidence.

## 4. Report

Quote the summary line and every problem line. Never summarize "tests pass" without having
run `sj verify` in this session after the last edit.

## Rationalizations

| Thought | Reality |
| --- | --- |
| "It should work now." | Run it. "Should" is not evidence. |
| "I ran it a minute ago." | You've edited since. Run it again. |
| "The subagent said it passes." | A report is a claim. Check the diff, run `sj verify`. |
| "The tests pass, so it's done." | Tests prove the scenarios you wrote. Check them against the request. |
| "It's a one-line change." | One-line changes break builds too. |
| "I'm confident." | Confidence is not a command output. |

## Red flags

Stop and run the gate if you're about to:

- write "done", "fixed", "passing", "ready" or "should work" without output from this turn,
- commit, push, open a PR or mark a task done with no `sj verify` since the last edit,
- pass on a subagent's success report without having looked at its diff,
- report only the lines that passed,
- describe a problem line as "just the gate being strict".
<!-- specjutsu:generated 8b8b9bc18c88bdc0 -->
