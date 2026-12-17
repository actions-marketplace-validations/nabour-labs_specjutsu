# Judge a commit by the scenarios its message names

## Why

The opt-in git hook refuses staged source files until the scenarios of the *active task* have a
red run, and the active task is the first unchecked one. When tasks are committed out of order
that is the wrong question, in both directions. With task 1.1 naming AUTH-005 and task 1.2 naming
AUTH-006, code for 1.2 is let through when only AUTH-005 has a red run, and refused (asking for
AUTH-005) when AUTH-006 has one.

A `feat(<ID>):` or `fix(<ID>):` message already says which scenarios the commit implements. A
pre-commit hook cannot read it, because git runs it before the message exists. A `commit-msg`
hook can.

## What Changes

- New `sj hook git commit-msg <file>`: a `feat` or `fix` subject whose scope is scenario IDs is
  judged by those IDs; any other message gets the existing active-task check.
- `sj init --agents git` installs its block in `commit-msg` instead of `pre-commit`.
- `sj init --agents git` and `sj update` move an installed `pre-commit` block to `commit-msg`.
- The lines init prints under `core.hooksPath`, and for a hook that would not run the block,
  name the `commit-msg` command.
- `sj hook git pre-commit` keeps working unchanged, for hooks wired by hand.

## Capabilities

- Modified: `adapters`

## Impact

- `crates/sj-core/src/hook.rs`: a decision for a set of named scenarios.
- `crates/sj-cli/src/main.rs`: the `commit-msg` event and its message-file argument.
- `crates/sj-adapters/src/git.rs`: which hook file holds the block, and the migration.
- `README.md`, `CHANGELOG.md`, and any `docs/` or `site/` page that describes the git hook.
- No new dependencies. No ledger format change.
