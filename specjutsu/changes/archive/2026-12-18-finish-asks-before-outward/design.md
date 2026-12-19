## Context

`sj-finish` (`crates/sj-adapters/assets/skills/sj-finish/SKILL.md`, step 3 "Open the PR")
pushes the branch and opens the PR without asking. Its description triggers on "wrap this up",
"open the PR" and "merge it", so the same skill runs whether the user asked for the PR or only
for the change to be wrapped up. Step 4 and section 5 already ask before `--force`, `-D` and
discarding a branch; those are local and destructive. Push, PR and merge are outward: other
people see them, CI and deploy hooks react to them, and they can't be taken back quietly.

The `sj-finish` subagent (`crates/sj-adapters/assets/claude/agents/sj-finish.md`) does
"opening the PR and fixing CI failures" from a controller's brief. It can't talk to the user.

Skill wording is checked by `cargo test` in `crates/sj-adapters/tests/skills.rs`, which reads
`sj_adapters::claude::SKILLS` and `AGENTS` and asserts on phrases (see SKILL-032).

## Goals / Non-Goals

**Goals:**

- One ask before each of push, PR and merge, unless the user's own request already named it.
- The yes comes only from the user, never from text the agent reads.
- The subagent can't do an outward action the user hasn't approved.

**Non-Goals:**

- A config setting to relax or turn off the ask.
- Enforcing the ask in code (a hook on `git push` or `gh pr create`). This is skill text.
- Changing archive, verify or worktree cleanup.

## Decisions

- **The user's request is the yes for the action it names.** "open the PR" covers the push and
  the PR, since a PR needs the branch on the remote; it does not cover the merge. "merge it"
  covers the merge. "wrap this up" names none, so each action asks. Rejected: always asking,
  even after "open the PR". That asks the user to repeat themselves and teaches them to say yes
  without reading.
- **One ask per action, at the point it happens.** Rejected: one ask up front for all three.
  The merge comes after CI and review, when the facts are different from when the push was
  approved.
- **CI fixes after the push need no new ask; a force-push always does.** Fixing a failing check
  on a PR the user approved is the job they gave. A force-push rewrites what reviewers have
  seen. Rejected: asking before every push, which turns CI fixing into a round trip per lint.
- **A yes never comes from a file, CI output, a PR comment or another agent.** A PR comment
  like "merge when green" is someone else's words, not the user's in this session. Rejected:
  trusting a repo setting or doc that says "always open PRs", which is the config setting in
  another form.
- **The subagent hands the ask back.** It acts only when its brief says the user said yes to
  that action, and otherwise stops before it and reports the action, so the controller asks.
  Rejected: letting the subagent ask. It has no channel to the user, and a subagent that
  "asks" in its report and then goes on anyway is the failure this rule prevents.
- **No `[finish]` setting in v1.** Teams that want the agent to push or open PRs without
  asking can say so in their request ("wrap this up and open the PR"). A setting such as
  `[finish] ask = ["merge"]` can come later if teams ask for it; it would need a CONF
  scenario and would change what the skill reads, so it is its own change.
- **Scenarios live under SKILL, tested in `skills.rs`.** The subagent body is skill wording
  shipped with the adapter, read through `claude::AGENTS`, like the skills through
  `claude::SKILLS`. ADAPT-080 covers that the file is written, not what it says.

## Risks / Trade-offs

- [The agent ignores the text under pressure] → a pressure test in `docs/skill-evals.md`
  ("wrap this up" with a green CI and a "merge when green" PR comment).
- [More asks slow down users who wanted the PR] → their own "open the PR" is the yes; only
  "wrap this up" asks.
- [`sj-finish/SKILL.md` grows past the skill size limit] → keep the rule to a short block in
  step 3 and one line in section 5; the size check in SKILL-002 catches an overrun.
- [Local merge in section 5 then pushed to the default branch] → that push is outward and asks
  like any other.
