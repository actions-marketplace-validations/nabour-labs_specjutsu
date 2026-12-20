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
