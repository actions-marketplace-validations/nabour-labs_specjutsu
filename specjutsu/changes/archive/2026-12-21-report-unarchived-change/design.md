## Context

A change is finished when every task in `tasks.md` is checked. It stays under `changes/` until
`sj spec archive` merges its deltas into `specs/`. Two checks run on a finished, unarchived
change in the normal flow:

- `sj-apply` runs `sj gate --base` after the last task and before the final review.
- `sj-finish` runs `sj verify` and continues to the archive only on `verify: ok`.

`gate::merge_approval` already applies a per-change check whose severity follows `mode`, and
`archive::finished` already finds finished changes for `sj spec archive --all-done`.

## Goals / Non-Goals

**Goals:**

- A pull request that finishes a change and doesn't archive it fails CI in the default mode.
- `sj verify` still says `verify: ok` just before the archive.
- Teams that archive after the merge can keep doing so with one setting.

**Non-Goals:**

- Failing unrelated pull requests over a leftover on the default branch.
- Archiving automatically.
- Checking in `sj gate --since`, which reads commit history, not open changes.

## Decisions

### The gate fails and verify warns

The gate decides what merges, so the failure belongs there. Severity is a failure in `guided` and
`strict` and a warning in `advisory`, as for `spec-changed`.

Rejected: a warning in the gate too, because CI would stay green and the retro's case would repeat.
Also rejected: a problem in `sj verify`, because `sj-finish` needs `verify: ok` before it archives.

### The local gate run before the final review fails too

The proof is recorded whatever the gate's result, so nothing is lost. The fix line says when to
archive, and `sj-apply` says the failure is expected.

Rejected: failing only when `CI` is set. The same commit would pass locally and fail in CI for a
reason nobody can see.

### Only the branch that finishes a change is told

`gate::prepare` already reads each base change's `approval` from the merge base's spec root. It
reads `tasks.md` the same way and keeps the names of the changes finished there. The names come from
the base's own spec root, so moving the spec root reports nothing new.

Rejected: warning or failing on every pull request until someone archives the leftover. Teams that
archive later would see it on all their work. `sj verify` keeps the leftover visible.

### One key, `[gate] unarchived`

It takes `"fail"` or `"warn"`, so the value says what the gate does. `advisory` still warns when the
key says `"fail"`, since no per-change check fails in that mode. The table is parsed by hand, as
`[overlap]` is, so a value of any type gets the documented message and an unknown key is named
`gate.<key>`.

Rejected: leaving those teams with `advisory` mode, which loosens their other checks. Also rejected:
an `Exempt:` line in each proposal, which repeats one team decision in every change.

### One definition of finished

`archive::finished`, the gate and verify share one function over the parsed tasks, so
`--all-done` archives exactly what the checks report. Parsing takes text, because the merge base's
`tasks.md` comes from git, not from disk.

### The fix line prints under a warning too

`GateReport::fixes` is keyed by the reported line. The text output looks fixes up for warnings as it
does for failures, and `--json` carries them already. The field's doc comment says so.
The Markdown report and the CI annotations stay as they are: the warning's text names the change.

## Risks / Trade-offs

- [Teams that archive later fail on upgrade] → the CHANGELOG entry is marked **BREAKING** and names
  the setting; the README's gate section does too.
- [Existing tests hold finished, unarchived changes and expect the gate to pass] → the test run after
  task 2.1 finds them. A fixture gets an open task or `[gate] unarchived = "warn"`, never a weaker
  assertion.
- [`sj-apply`'s body is close to its 6,000-byte limit] → shorten nearby wording without changing its
  meaning if the sentence doesn't fit.
- [The setting is refused by older `sj` releases] → the CHANGELOG lists the key under the release that adds it.
