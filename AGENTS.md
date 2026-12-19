<!-- specjutsu:begin -->
## specjutsu

This project uses specjutsu: every behaviour is a scenario with an ID, every
scenario has a test, and each test must fail before its code is written.

- Lifecycle: explore → propose → clarify → tests → implement → review → verify → finish.
- Start with `sj status`, then `sj next` for the task's scenarios, files and test commands.
  Don't read whole spec folders or raw test logs.
- Write the failing test first and run `sj test <ID>`. Don't edit source files until the
  task's scenarios have a red run; some agents' hooks block those edits.
- Close tasks with `sj task done <change> <task>`, never by editing the checkbox.
- Before saying anything is done, run `sj verify`. Only `verify: ok` means done.
- A one-scenario fix takes the small path: start it with `sj spec new --small`.
- If another branch took a scenario ID, run `sj ids rebase --base <base>`.
- Where you can, have one subagent write the failing tests and another make them pass
  without editing them. The `review:` line of `sj next` says when to review.

`sj update` rewrites only this block, so edit above or below it.
<!-- specjutsu:end -->
