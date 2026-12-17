# Fail the gate when a test was weakened after its red commit

## Why

The gate proves a scenario by running head's tests twice: on the base code, where they must
fail, and at head, where they must pass. Both runs use the test as it is at head. Nothing
compares it with the test that was committed as red.

So an agent can commit a correct failing test, then edit it in its `feat` commit until lazy
code passes. Reproduced: TXT-002 says `slugify("  Hello,  World! ")` returns `"hello-world"`.
The `feat` commit changed the input to `"Hello World"` and added
`s.to_lowercase().replace(' ', "-")`. `sj verify` printed `verify: ok` and `sj gate` printed
`gate: pass — 1 scenario proven (1 red:compile)`, with the scenario false. Only an LLM
reviewer stood in the way, and the gate's promise is that it doesn't need one.

## What Changes

- For each added or modified scenario, `sj gate` finds the last `test(<ID>)` commit on the
  branch. When the scenario's tests differ from that commit, it runs the committed version
  against head's code.
- The committed version passes: nothing is reported. Renames, formatting and added
  assertions are fine.
- The committed version fails: the gate fails as `test-weakened <ID>`.
- The committed version no longer compiles or loads: the gate fails as `test-changed <ID>`,
  and the fix is to commit the updated test as `test(<ID>): …`.
- A `test(<ID>)` commit that edits the tests after the scenario's code is allowed, and
  listed as a warning naming the commit, so the reviewer sees it.
- A branch without `test(<ID>)` commits is gated as it is today.

## Capabilities

- Modified: `gate`

## Impact

- `crates/sj-core/src/gate.rs` and a new module beside it, README, the manual, CHANGELOG.
- One extra test run for scenarios whose own test functions or support files changed after
  their `test` commit. No extra run otherwise.
- **BREAKING** for a pull request that weakens a test after its red commit, which is the
  point, and for one that changes a test's API calls in a `feat` commit, which needs a
  `test(<ID>)` commit instead.
