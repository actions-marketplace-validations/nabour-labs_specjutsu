<!-- specjutsu:begin -->
## specjutsu

This project uses specjutsu: every behaviour is a scenario with an ID, every
scenario has a test, and each test must fail before its code is written.

- Start with `sj status`, then `sj next` for the task's scenarios, files and tests.
  Don't read whole spec folders or raw test logs.
- Write the failing test first and run `sj test <ID>`. Edits to source files are blocked
  until the task's scenarios have a red run.
- Close tasks with `sj task done <change> <task>`, never by editing the checkbox.
- Before saying done, run `sj verify`. Only `verify: ok` means done.
- Implement with `sj-apply`: it runs the `sj-tests`, `sj-implement` and `sj-review`
  subagents and follows the `review:` line of `sj next`. Set their models in `[models]`.
- A one-scenario fix takes the small path: `sj spec new --small`.
- If another branch took a scenario ID, run `sj ids rebase --base <base>`.
- Lifecycle: sj-explore → sj-propose → sj-clarify → sj-apply (tests → implement → review) → sj-review → sj-finish.
- Also: sj-verify before "done", sj-debug for bugs, sj-principles for rules, sj-onboard for a tour.

`sj update` rewrites only this block, so edit above or below it.
<!-- specjutsu:end -->
