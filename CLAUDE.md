<!-- specjutsu:begin -->
## specjutsu

This project uses specjutsu: every behaviour is a scenario with an ID in the spec folder,
every scenario has a test, and each test must fail before its code is written.

- Start with `sj status`, then `sj next` for the task's scenarios, files and test commands.
  Don't read whole spec folders or raw test logs.
- Write the failing test first and run `sj test <ID>`. Edits to source files are blocked
  until the task's scenarios have a red run.
- Close tasks with `sj task done <change> <task>`, never by editing the checkbox.
- Before saying anything is done, run `sj verify`. Only `verify: ok` means done.
- Implement with `sj-apply`: it dispatches the `sj-tests`, `sj-implement` and `sj-review`
  subagents and follows the `review:` line of `sj next`. Set their models in `[models]`.
- A one-scenario fix takes the small path: start it with `sj spec new --small`.
- Lifecycle: sj-explore → sj-propose → sj-clarify → sj-apply (tests → implement → review) → sj-review → sj-finish.
- Also: sj-verify before "done", sj-debug for bugs, sj-principles for rules, sj-onboard for a tour.

`sj update` rewrites only this block; text above and below it is kept, so edit there.
<!-- specjutsu:end -->
