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
skips the tests on the PR. `lint`, `adapters`, `trace` and `gate` still run, and the push to
`main` runs every job, `test` included, after the PR lands.

- Leave the label off if the PR touches anything under `crates/`, a test, `Cargo.toml`,
  `Cargo.lock` or `rust-toolchain.toml`. Those TOML files change the build, so they need the
  tests. Leave it off when you're unsure.
- Add it when you open the PR: `gh pr create --label skip-tests`. On an open PR, use
  `gh api -X POST repos/nabour-labs/specjutsu/issues/<number>/labels -f 'labels[]=skip-tests'`,
  because `gh pr edit` fails in this repository.
- If a later commit touches code, remove it:
  `gh api -X DELETE repos/nabour-labs/specjutsu/issues/<number>/labels/skip-tests`.

## Merging pull requests

`main` has no merge queue. A PR runs the fast checks (`lint`, `adapters`, `trace`, `gate`) and
the tests on Linux. Once merged, the push to `main` runs the full suite on Linux, macOS and
Windows.

- Merge your own PR, without asking, once all of these hold:
  - it does work the user asked for;
  - `sj verify` prints `verify: ok`, and the final `sj-review` approved the PR's current head
    (a PR with no change folder, such as a docs or config fix, skips this one);
  - the latest push run on `main` passed, unless this PR fixes that failure: don't add other
    merges on top of a red `main`;
  - it changes none of `.github/`, `AGENTS.md`, `CLAUDE.md`, `specjutsu.toml`, `Cargo.toml`'s
    version or `CHANGELOG.md`'s release headings. Those need the user's yes.

  Merge it with `gh pr merge <number> --auto --merge`: GitHub merges once every required check
  passes, and `gh` needs the method when it runs without a terminal. Merge commits are the only
  method `main` allows, so the `test(<ID>): red` and `feat(<ID>): green` commits stay on `main`.
  Never pass `--admin`: it skips the required checks. Pushing a release tag stays the user's
  call.
- Don't merge `main` into a PR branch just to bring it up to date. Merge `main` in when the PR
  has a conflict, when `gate` fails because `main` moved (for example a scenario ID taken), or
  when you are about to change it.
- If CI fails on `main` after a merge, fixing it comes first. Find the run with
  `gh run list --branch main --event push --limit 5`, and open a fix PR from the latest `main`.
  The fix PR follows the same rules, so you may merge it once it is green.
