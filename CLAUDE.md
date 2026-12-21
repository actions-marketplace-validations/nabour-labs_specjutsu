<!-- specjutsu:begin -->
## specjutsu

This project uses specjutsu: every behaviour is a scenario with an ID and a test,
and each test must fail before its code exists.

- Start with `sj status`, then `sj next` for a task's scenarios, files and tests.
  Don't read whole spec folders or raw test logs.
- Write the failing test first and run `sj test <ID>`. Source edits are blocked
  until the task has a red run.
- Close tasks with `sj task done <change> <task>`, never by hand.
- Before saying done, run `sj verify`. Only `verify: ok` means done.
- Once the user agrees to the specs, run `sj spec approve <change>`.
- Implement with `sj-apply`: it runs `sj-tests`, `sj-implement` and `sj-review`
  subagents per `sj next`'s `review:` line. Set models in `[models]`.
- Start a one-scenario fix with `sj spec new --small`.
- If another branch took a scenario ID, run `sj ids rebase --base <base>`.
- Lifecycle: sj-explore → sj-propose → sj-clarify → approve → sj-apply (tests → implement → review) → sj-review → sj-finish.
- Also: sj-verify before "done", sj-debug for bugs, sj-principles for rules, sj-onboard for a tour, sj-orchestrate for batches.

`sj update` rewrites only this block; edit outside it.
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
