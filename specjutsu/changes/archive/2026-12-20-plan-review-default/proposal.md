## Why

The plan review checks scenarios, coverage and task order before any test is written, which
is the cheapest point to catch a wrong plan. It is off unless a project sets
`[review] plan = true`, so most changes in the skills chain skip it. It should run unless a
project turns it off.

Size: small

## What Changes

- **BREAKING** `[review] plan` defaults to true. A project with no `[review]` table, or one
  that leaves `plan` out, now gets `plan` first on the `review:` line of `sj next` and
  `"plan": true` in `--json`, so `sj-apply` runs the plan review. `plan = false` turns it off.
- The README, the manual and the `sj-apply` skill show the new default.

## Capabilities

### Modified Capabilities

- `config`
- `loop`

## Impact

`Review::default` in `crates/sj-adapters/src/stages.rs`, the `sj next` tests, the
`sj-apply` skill and its generated copies, `README.md`, `site/` and `CHANGELOG.md`.
