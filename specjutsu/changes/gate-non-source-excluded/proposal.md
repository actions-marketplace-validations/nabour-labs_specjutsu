## Why

`sj gate` fails a pull request with `unspecified change` when it touches source files that no
scenario covers. Some files hold no behaviour a scenario could check: infrastructure as code
(`sst.config.ts`, Terraform, CDK stacks), generated files committed next to source (SST's
`sst-env.d.ts`), and build configuration (`Dockerfile`). Projects can already declare these with
a top-level `non_source = [...]` in `specjutsu.toml`, but almost nobody finds it. In user
feedback, a PR that only added `sst.config.ts` and eight generated `sst-env.d.ts` files failed,
and the only way through the user found was a placeholder spec change.

`explain-gate-failures` gave the failure a fix hint (add a scenario or exempt the change), but
the hint doesn't mention `non_source`. And when `non_source` does leave files out, nothing says
so, so a broad glob could hide real source changes without anyone seeing.

## What Changes

- The `unspecified change` fix hint also offers `non_source`, for files with no behaviour to
  test (infrastructure, generated or build files). `sj verify` and the PR comment show the same
  hint, since they reuse it.
- `sj gate`, `sj verify` and the PR comment print an `info` line listing the changed files the
  project's `non_source` globs left out; `--json` lists them under `excluded`.
- The sj-verify skill's fix for `unspecified change` mentions `non_source`.
- README and manual document `non_source` with the source rules.

Not in this change: a new `[gate].exclude` key (it would duplicate `non_source`), and `sj adopt`
suggesting `non_source` defaults (change `adopt-suggest-non-source`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `gate`: `non_source` in the unspecified-change hint; the excluded-files line.
- `loop`: `sj verify` prints the excluded-files line.
- `ci`: the PR comment lists excluded files.
- `skills`: the sj-verify skill's row for `unspecified change`.

## Impact

- `crates/sj-core/src/gate.rs` (hint text; Classifier keeps `non_source` globs apart; report
  gains the excluded files), `crates/sj-core/src/ci.rs`, `crates/sj-core/src/agent_loop/verify.rs`,
  `crates/sj-cli/src/main.rs`.
- `skills/sj-verify/SKILL.md` and its generated copies.
- `README.md`, `site/manual.html`, `CHANGELOG.md`.
- No config format change; JSON output gains fields only.
