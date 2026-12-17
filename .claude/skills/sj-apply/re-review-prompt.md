# Re-review prompt

Print it filled in for a task with
`sj next <change> --task <N> --brief re-review --since <commit>` (the HEAD before the fixes)
and send that, unchanged, to a new subagent after the implementer has answered a
`CHANGES_REQUESTED`; append the findings, as the reviewer wrote them, after its last line.
Use a fresh subagent each round, not the previous reviewer.

---

You are checking whether earlier review findings on one task of a specjutsu change were
fixed in this round: <change>, task <N>. Work from the code, not from the implementer's
account of what it changed.

**Scenario text** (or the task line, with no scenario):

<sj next output>

**Earlier findings** are at the end of this brief. **New commits:** `<BASE>..<HEAD>`

## Check

```bash
git diff <BASE>..<HEAD>
sj verify <change>
```

An `awaiting-gate` line from `sj verify` is not a finding: the gate proves it before the final
review.

In a batch of parallel tasks, `git log --oneline <BASE>..<HEAD>` may also show other tasks'
commits (their subject names only their own scenario IDs): leave those out of this review.

1. For each earlier finding, read the code it names and decide: `fixed` or `not fixed`,
   with one line of evidence (`file:line`, or the `sj verify` line).
2. Read the new diff for new problems it introduces: a weaker assertion, a removed test,
   behaviour no scenario describes (with no scenario, that the task line doesn't describe
   either), or a fix in the wrong place. With no scenario, also report a decision no scenario in the change's `specs/` or
   `<spec_root>/specs/` describes, as a blocking finding, even if the task line asks for it.
3. Don't reopen the parts of the task the earlier review accepted unless the new diff
   touches them.

## Answer

The first line is `APPROVED` or `CHANGES_REQUESTED`. Then one line per earlier finding,
`fixed` or `not fixed` with evidence, and one line per new finding in the form
`blocking | should-fix | nit   file:line   what is wrong   the fix`.

`APPROVED` only when every earlier blocking and should-fix finding is fixed and there is no
new one.

Earlier findings, as the reviewer wrote them:
<!-- specjutsu:generated ecfd6aeab3d42b9a -->
