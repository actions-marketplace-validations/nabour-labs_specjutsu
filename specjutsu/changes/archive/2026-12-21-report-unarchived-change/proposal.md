## Why

A finished change can merge without being archived while every check is green. PR #224 merged with
all its tasks done and its folder still under `specjutsu/changes/`. `sj verify` said `verify: ok`,
`sj gate --base main` passed, and all 7 CI checks passed, so its deltas were not in `specs/` until
a follow-up commit (`specjutsu/changes/archive/2026-12-21-reviewers-allow-dropped-then/retro.md`).

`sj-finish` archives in the same pull request, but nothing checks that it ran. Until someone
notices, `specs/` is out of date and `sj status` lists a finished change as open.

## What Changes

- **BREAKING** `sj gate --base` fails with `unarchived <change> (<n>/<n> tasks done)` when the
  branch finishes a change and leaves it under `changes/`. The fix line names
  `sj spec archive <change>`. In `advisory` mode it is a warning.
- The gate says nothing about a change that was already finished on the merge base, so a leftover
  doesn't fail unrelated pull requests.
- `sj verify` prints the same line and fix as a warning for every finished open change, in every
  mode, and still ends with `verify: ok`.
- A new setting, `[gate] unarchived = "warn"`, makes the gate's failure a warning. It is for teams
  that archive after the merge or in a separate pull request. The default is `"fail"`.
- The `sj-apply` skill says that an `unarchived` failure is expected at its gate run, before the
  final review.
- The `sj-finish` skill tells a project that archives after the merge to set
  `[gate] unarchived = "warn"`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`: the unarchived-change check.
- `loop`: the `sj verify` warning.
- `config`: the `[gate]` table.
- `skills`: one sentence each in `sj-apply` and `sj-finish`.

## Impact

- Code: `crates/sj-core/src/gate.rs`, `crates/sj-core/src/agent_loop/verify.rs`,
  `crates/sj-core/src/config.rs`, `crates/sj-core/src/authoring/`, `crates/sj-cli/src/main.rs`.
- Skills: `skills/sj-apply/SKILL.md`, `skills/sj-finish/SKILL.md` and their installed copies.
- Docs: `README.md`, `site/manual.html`, `CHANGELOG.md`.
- Teams that archive after the merge must set `[gate] unarchived = "warn"` when they upgrade.
- An older `sj` refuses a `specjutsu.toml` with the new `[gate]` table, as with any new key.
- This repository's CI gates with a pinned release, so the check protects it only after the next
  release and a pin bump.

## Clarifications

- Is it a problem or a warning, and in which modes? → The gate fails in `guided` and `strict` and
  warns in `advisory`. `sj verify` only warns and still prints `verify: ok`.
- What happens at `sj-apply`'s gate run before the final review? → It fails there too, and the
  skill says that is expected.
- Do teams that archive in a separate pull request get a way out? → Yes, `[gate] unarchived = "warn"`,
  with `"fail"` as the default, and an upgrade note in the CHANGELOG.
- Is a change already unarchived on the base reported on unrelated pull requests? → Not by the
  gate. `sj verify` still warns about it.
- Does `sj-finish` name the setting for teams that archive after the merge? → Yes, in this change
  (raised by the final review).
