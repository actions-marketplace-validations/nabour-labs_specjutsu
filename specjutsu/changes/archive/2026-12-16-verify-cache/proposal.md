## Why

`sj verify` runs every scenario test of a change each time it is called, and one task calls it
four to six times: the reviewer, the controller after `APPROVED`, each re-review, the final
review, `sj-verify` and `sj-finish`. Most of those calls see exactly the same work tree, so the
tests run again for an answer the ledger already holds. Transcripts of this repository's
`sj-apply` runs show reviewers and controllers re-running verify on an unchanged HEAD.

Its problem lines also lean on the `sj-verify` skill: only `unproven`, `unspecified change`,
`id-clash` and `audit` lines print a `fix:`. For the rest the agent has to load a 1,100-word
skill with a table that explains each line. The tool should say what to do, so the skill can
shrink to the rules that are not in the output.

## What Changes

- `sj verify` reuses a scenario's latest run when it passed, ran every test now linked to the
  scenario, and was recorded on the same work tree (the ledger's tree hash), or one that differs only in Markdown
  under the spec root, so ticking a task or editing a spec keeps it. It prints
  `info    cached <IDs> (same tree as their last passing run; --fresh re-runs them)` and
  records nothing new for them. A changed file, a failing run or a run that missed a linked
  test runs the scenario again.
- `sj verify --fresh` runs every scenario, as today.
- `sj verify --json` lists the reused scenarios under `cached`.
- Every `untested`, `failing`, `build-failed`, `orphan`, `uncovered`, `unknown`, `clarify` and
  `archive` problem line is followed by a `fix:` line.
- The `sj-verify` skill drops its table of problem lines and is at most 500 words. Its rule on
  `non_source` for unspecified changes is already in the CLI's `fix:` line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `loop`: verify reuses runs of an unchanged tree, and every problem line has a fix.
- `run`: a target-scoped Cargo run records only the scenarios whose tests it built.
- `skills`: a shorter `sj-verify`.

## Impact

- `crates/sj-core/src/agent_loop/verify.rs`, `crates/sj-core/src/run/mod.rs` (RUN-052),
  `crates/sj-core/src/ledger.rs` (the tree is hashed when a run starts).
- `crates/sj-cli/src/main.rs` (`--fresh`, the `cached` line).
- `crates/sj-adapters/assets/skills/sj-verify/SKILL.md` and its generated copies.
- `site/manual.html`, `README.md`, `CHANGELOG.md`.
- No change to `sj gate`: CI still runs every test.
