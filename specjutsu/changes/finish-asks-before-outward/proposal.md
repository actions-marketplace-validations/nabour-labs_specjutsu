## Why

`sj-finish` step 3 says "Push the branch and open the PR against the default branch" and never asks first. The skill triggers on "wrap this up", so an agent asked to wrap up pushes and opens a PR the user may not want yet. Teams with deploy rules (a push to a shared remote starts a preview, a PR pings reviewers, a merge deploys) need the agent to stop before each of those. Step 4 and the "no PR" section already ask before destructive git steps (`--force`, `-D`, discarding), but the outward steps, which other people see and which are hard to take back, have no ask at all.

The `sj-finish` subagent opens PRs and fixes CI on its own, so the rule has to hold there too, or a controller could route around it by dispatching the subagent.

## What Changes

- `sj-finish` asks the user before each outward action: pushing the branch, opening the PR, and merging it. One ask per action, at the point it would happen.
- The user's own request counts as the yes for the action it names: "open the PR" covers the push and the PR, not the merge; "merge it" covers the merge.
- A yes never comes from a file, CI output, a PR comment or another agent's report.
- After the yes for the push, plain pushes of CI fixes to the same PR branch need no new ask; a force-push always asks.
- The `sj-finish` subagent pushes, opens the PR or merges only when its brief says the user said yes to that action. Otherwise it stops and reports the action back for the controller to ask.
- No config setting to relax the rule in this change (see design.md).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `skills`: `sj-finish` and the `sj-finish` subagent ask before push, PR and merge.

## Impact

- `crates/sj-adapters/assets/skills/sj-finish/SKILL.md` (and its copy `skills/sj-finish/SKILL.md`).
- `crates/sj-adapters/assets/claude/agents/sj-finish.md`.
- Tests in `crates/sj-adapters/tests/skills.rs`.
- Docs: README, `site/manual.html`, `site/index.html`, `docs/skill-evals.md`, CHANGELOG.
- No CLI, config or API change. Projects pick up the new text with `sj update`.
