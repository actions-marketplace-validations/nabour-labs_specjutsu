<!-- specjutsu:begin -->
## specjutsu

This project uses specjutsu: every behaviour is a scenario with an ID, every
scenario has a test, and each test must fail before its code is written.

- Start with `sj status`, then `sj next` for a task's scenarios, files and tests.
  Don't read whole spec folders or raw test logs.
- Write the failing test first and run `sj test <ID>`. Source edits are blocked
  until the task's scenarios have a red run.
- Close tasks with `sj task done <change> <task>`, never by editing the checkbox.
- Before saying done, run `sj verify`. Only `verify: ok` means done.
- Implement with `sj-apply`: it runs `sj-tests`, `sj-implement` and `sj-review`
  subagents and follows the `review:` line of `sj next`. Set their models in `[models]`.
- Start a one-scenario fix with `sj spec new --small`.
- If another branch took a scenario ID, run `sj ids rebase --base <base>`.
- Lifecycle: sj-explore → sj-propose → sj-clarify → sj-apply (tests → implement → review) → sj-review → sj-finish.
- Also: sj-verify before "done", sj-debug for bugs, sj-principles for rules, sj-onboard for a tour, sj-orchestrate for a batch of features.

`sj update` rewrites only this block; edit outside it.
<!-- specjutsu:end -->
