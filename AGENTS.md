<!-- specjutsu:begin -->
## specjutsu

This project uses specjutsu: every behaviour is a scenario with an ID and a test,
and each test must fail before its code exists.

- Lifecycle: explore → propose → clarify → approve → tests → implement → review → verify → finish.
- Once the user agrees to the specs, run `sj spec approve <change>`.
- Start with `sj status`, then `sj next` for the task's scenarios, files and tests.
  Don't read whole spec folders or raw test logs.
- Write the failing test first and run `sj test <ID>`. Don't edit source files until the
  task's scenarios have a red run; some agents' hooks block those edits.
- Close tasks with `sj task done <change> <task>`, never by editing the checkbox.
- Before saying done, run `sj verify`. Only `verify: ok` means done.
- Start a one-scenario fix with `sj spec new --small`.
- If another branch took a scenario ID, run `sj ids rebase --base <base>`.
- Where you can, have one subagent write the failing tests and another make them pass
  without editing them. The `review:` line of `sj next` says when to review.

`sj update` rewrites only this block, so edit above or below it.
<!-- specjutsu:end -->

## Pull requests that need no tests

Add the `skip-tests` label to a PR when nothing in it can change what `cargo test` checks:
`specjutsu.toml`, CI workflows, docs, comments, or formatting and other lint-only fixes. CI then
skips the `test` jobs on the PR. `lint`, `adapters`, `trace` and `gate` still run, and the merge
queue runs every job, `test` included, before the PR lands on `main`.

- Leave the label off if the PR touches anything under `crates/`, a test, `Cargo.toml`,
  `Cargo.lock` or `rust-toolchain.toml`. Those TOML files change the build, so they need the
  tests. Leave it off when you're unsure.
- Add it when you open the PR: `gh pr create --label skip-tests`. On an open PR, use
  `gh api -X POST repos/nabour-labs/specjutsu/issues/<number>/labels -f 'labels[]=skip-tests'`,
  because `gh pr edit` fails in this repository.
- If a later commit touches code, remove it:
  `gh api -X DELETE repos/nabour-labs/specjutsu/issues/<number>/labels/skip-tests`.

## Merging pull requests

`main` lands PRs through a GitHub merge queue. The queue runs CI again on top of the latest
`main`, every job included (`test` too, even on a `skip-tests` PR), and merges only if it passes.

- Merging is the user's call. Queue a PR only when the user asks, with
  `gh pr merge <number> --auto`. The queue sets the merge method. Never pass `--admin`: it
  skips the queue.
- Don't merge `main` into a PR branch just to bring it up to date: the queue does that. Merge
  `main` in when the PR has a conflict or you are about to change it.
- If the queue removes a PR, a check failed or timed out on the combined commit. Find the run
  on its `gh-readonly-queue/main/...` branch with
  `gh run list --event merge_group --limit 5`, fix the cause on the PR branch, push, and leave
  re-queueing to the user.
