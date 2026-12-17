# Choose whether one subagent or two works a task

## Why

`sj-apply` gives every task with a scenario to two subagents: `sj-tests` writes the failing
test, then `sj-implement` writes the code. The second one starts cold, reads the same
scenario and most of the same files, and runs the tests again. On a task with one plain
scenario that handover costs more than the work. In the last change, several tasks took
under a minute to test and then five or more to pass to and through an implementer.

The split also buys something real: the agent writing the code did not write the test it has
to satisfy. So a project should be able to choose, and nothing should change for one that
does not.

## What Changes

- New `[apply]` table in `specjutsu.toml` with one key, `pairing`:
  - `split` (default): a test-writer and then an implementer, as today
  - `single`: one subagent writes the failing test, records red, then writes the code
  - `auto`: `single` for a task naming exactly one scenario with no `FOR ALL`, otherwise `split`
- `sj next` prints `pairing: split` or `pairing: single` for a task that names a scenario, with
  `auto` already resolved. A `(no-scenario: …)` task gets no line.
- `sj next --brief single` prints the prompt for the one subagent, from a new
  `sj-apply/single-prompt.md`.
- The Claude Code adapter writes a fifth agent, `sj-single`, on the `tests` stage's model.
- `sj-apply` follows the `pairing:` line. A `single` task is always reviewed, whatever
  `per_task` says. Findings still go to `sj-tests` or `sj-implement`, as today.
- The task reviewer reports a `feat` commit that edits the task's tests, for both pairings.

## Capabilities

- Modified: `loop`, `config`, `adapters`, `skills`

## Impact

- `crates/sj-core` (config, `sj next`, briefs), `crates/sj-cli` (`--brief single`),
  `crates/sj-adapters` (agent and prompt assets), `skills/sj-apply`
- README, CHANGELOG, `site/manual.html`
- No change to the ledger, `sj verify`, the gate or commit messages
- An older `sj` rejects a `specjutsu.toml` that has `[apply]`, since unknown keys are errors.
  A team has to upgrade before anyone commits the setting.
