## Why

`sj next <change> --task <N>` refuses a task that is done. A reviewer who comes after every task
is checked, such as the final reviewer of a finished change, can't print that task's brief
without a scratch copy of the change. `--brief` only prints a prompt filled in for a task, so it
can describe a finished one.


Size: small

## What Changes

- `sj next <change> --task <N> --brief <stage>` accepts a task that is done. Without `--brief`,
  and with no change named, `--task` still needs an open task.

## Capabilities

### New Capabilities


### Modified Capabilities

- loop: `sj next --task`.

## Impact

`crates/sj-core/src/agent_loop/next.rs` and `brief.rs`; README and CHANGELOG.
