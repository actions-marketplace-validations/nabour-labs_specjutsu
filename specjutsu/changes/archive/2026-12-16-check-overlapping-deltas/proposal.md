## Why

Two open changes can edit the same requirement. Nothing says so until `sj spec archive` refuses
them in one run (SPEC-032), after both are written and reviewed; the second delta then has to be
re-copied from the first's merged text by hand, which is where mistakes happen. User feedback asked
for the overlap to show earlier, naming the open change that already owns the requirement.

## What Changes

- `sj spec check <change>` warns once for each requirement the change edits (MODIFIED, REMOVED or
  RENAMED from) that another open change also edits, naming that change. It is a warning: the
  check's exit code and `clean` status do not change.
- Archived changes and ADDED requirements are not counted.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `authoring`: one ADDED requirement. The existing check and archive requirements are not edited.

## Impact

- `crates/sj-core/src/authoring/check.rs`, a shared helper from `authoring/archive.rs` (`edited`),
  `crates/sj-cli/tests/spec_cmd.rs`.
- `site/manual.html` (`sj spec check`), `CHANGELOG.md`, and the `sj-propose` skill's check step if
  it fits under its 6,000-byte limit (otherwise left alone).
