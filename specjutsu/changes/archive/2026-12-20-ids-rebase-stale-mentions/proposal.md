## Why

`sj ids rebase` renumbers a clashing ID in the delta spec, `tasks.md` and the linked tests, and
says nothing about any other place that names it. In nabour-labs/specjutsu#208 a doc comment in
`ids/rebase.rs` kept citing IDS-048 and IDS-049 after they became IDS-059 and IDS-060. Those
numbers now belong to main's scenarios, so the comment pointed at the wrong ones, and only the
final review caught it.

Size: small

## What Changes

- `sj ids rebase` lists each line of the branch that still names the old ID, as
  `still names <OLD>: <file>:<line>`, under that ID's `renumbered` line. It doesn't edit them:
  after a clash the old ID is a valid reference to the base's scenario, so only a reader can
  tell which one a comment means.
- A line the base tip has in the same file is the base's own mention and is not listed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ids`: a new requirement for `sj ids rebase`.

## Impact

`crates/sj-core/src/ids/rebase.rs`, the printing in `crates/sj-cli/src/main.rs`, README,
site/manual.html and CHANGELOG. No flag, config key or exit code changes.
