## ADDED Requirements

### Requirement: sj-retro reads the evidence a finished change leaves outside a batch
The installed `sj-retro/SKILL.md` SHALL tell the agent to read, besides the evidence in
SKILL-086, the change's token use from `sj usage <change> --json` per stage and model, and the
review comments on the change's PR (`gh pr view <pr> --comments`). It SHALL say that `sj usage`
counts only Claude Code sessions, and that when it reports no session the retro goes on without
it. A proposal to change `[models]` SHALL cite the stage's tokens from `sj usage` when it has
them, and otherwise that stage's review rounds or repeated reds.

#### Scenario: SKILL-110 The retro reads usage and PR comments
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `sj usage <change> --json` and `gh pr view` with `--comments`, says the retro goes on without usage when `sj usage` finds no session, and says a `[models]` proposal cites the stage's tokens, or without usage that stage's review rounds or repeated reds

### Requirement: sj-retro runs after the merge, before the worktree is removed
The installed `sj-retro/SKILL.md` SHALL say it runs once the change's PR has merged, from the
worktree the change was built in, before that worktree is removed, because the ledger
`sj ledger` reads lives in that worktree. It SHALL read the change from
`<spec_root>/changes/archive/<date>-<change>/` when the change is archived.

#### Scenario: SKILL-111 The retro runs after the merge from the change's worktree
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says to run once the PR has merged, from the change's worktree and before it is removed, giving the ledger as the reason, and names `changes/archive/` as where an archived change is read

### Requirement: sj-retro records what is left open
Outside a batch, the installed `sj-retro/SKILL.md` SHALL write the proposals that got no answer,
and each issue-ready report, to `<spec_root>/changes/archive/<date>-<change>/retro.md`, always written as that full path
(a bare file name would read as a missing reference to the skill check). It SHALL commit that file and the approved
changes on a branch of their own, started from the latest default branch, with a follow-up PR,
following `sj-finish`'s asks for the push and the PR. With nothing to record and nothing
approved, it SHALL make no branch and no file.

#### Scenario: SKILL-112 Open proposals and reports are written down
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `<spec_root>/changes/archive/<date>-<change>/retro.md` as the file for unanswered proposals and issue-ready reports outside a batch, says that file and the approved changes go on their own branch and PR with the push and the PR each asked for, and says to make neither when there is nothing to record or apply

### Requirement: sj-finish offers the retro
The installed `sj-finish/SKILL.md` SHALL, in its after-the-merge step, offer `sj-retro` before it
removes the change's worktree, and SHALL skip the offer when the session was started for a batch
that runs the retro itself.

#### Scenario: SKILL-113 sj-finish offers sj-retro before removing the worktree
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its "After the PR merges" step names `sj-retro`, the offer comes before `git worktree remove`, and it says to skip the offer in a session started for a batch that runs the retro

### Requirement: The orchestrator feeds its batch record into sj-retro
The installed `sj-retro/SKILL.md` SHALL say that when it runs for a feature of a batch that has a
batch record, the agent also reads the feature's `QUESTION`, `BLOCKED` and
`STATUS <feature> note:` messages in the batch record, and writes the unanswered proposals and
the issue-ready reports to the batch record instead of the file in SKILL-112. It SHALL read
the feature's ledger with `sj ledger --root <feature worktree>`, without editing that worktree,
before the worktree is removed. In a batch it
SHALL run `sj usage` only when `[orchestrate]` has `usage = true`. Because the
shared `.agents/skills/` copy may not name the Claude-only orchestrator (ADAPT-116),
`sj-retro` SHALL NOT name `sj-orchestrate`.

#### Scenario: SKILL-114 In a batch the record is both input and output
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says that for a feature with a batch record it reads the `QUESTION`, `BLOCKED` and `note:` messages there and writes unanswered proposals and reports there, that it reads the ledger with `sj ledger --root <feature worktree>`, that in a batch it runs `sj usage` only under `usage = true`, and it does not contain `sj-orchestrate`

## MODIFIED Requirements

### Requirement: The skill set covers every replaced workflow
specjutsu SHALL ship the skills `sj-explore`, `sj-propose`, `sj-clarify`, `sj-principles`, `sj-apply`, `sj-debug`, `sj-review`, `sj-verify`, `sj-finish`, `sj-retro` and `sj-onboard`. `skills/COVERAGE.md` SHALL map every Superpowers skill (except `writing-skills` and `using-superpowers`), every OpenSpec workflow command, and every Spec Kit command to exactly one of them.

#### Scenario: SKILL-001 Coverage is complete
- **WHEN** the coverage check reads `skills/COVERAGE.md` and the lists of Superpowers skills, OpenSpec commands (explore, propose, apply, archive, sync, update, onboard) and Spec Kit commands (constitution, specify, clarify, plan, tasks, analyze, checklist, implement)
- **THEN** every listed item maps to one existing `sj-*` skill, and the check fails naming any item that is missing

### Requirement: sj-orchestrate runs a retro before it records usage and archives
The installed `sj-orchestrate` skill SHALL name the `sj-retro` skill, and SHALL run it for each
merged feature's change after the merge and before `sj usage` is recorded and the session is
archived. It SHALL no longer ship a `retro.md` reference.

#### Scenario: SKILL-085 The retro comes between the merge and the usage record
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it names `sj-retro`, the retro step appears after merging and before `sj usage` and archiving the session, and the `sj-orchestrate` folder has no `retro.md`

### Requirement: The retro reads the feature's evidence
The installed `sj-retro/SKILL.md` SHALL tell the agent to read, for the change: `sj ledger`
(scenarios red more than once, or green without a red), the review rounds (the `fix(<ID>)`
commits and each `CHANGES_REQUESTED` verdict, and tasks that reached `max_rounds`), the subagent
statuses `BLOCKED`, `NEEDS_CONTEXT` and `DONE_WITH_CONCERNS`, the questions `sj-clarify` asked,
and the last report of the session that built the change. It SHALL turn each finding into one
improvement with the evidence it rests on, and drop a finding no evidence supports.

#### Scenario: SKILL-086 The retro names its inputs
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `sj ledger`, `fix(<ID>)` commits, `CHANGES_REQUESTED`, `max_rounds`, `BLOCKED`, `NEEDS_CONTEXT`, `DONE_WITH_CONCERNS`, `sj-clarify` questions and the building session's last report, and says each proposal cites its evidence

### Requirement: Retro proposals target what the project owns
The installed `sj-retro/SKILL.md` SHALL send proposals only to project-owned things:
`<spec_root>/principles.md` through `sj-principles`, `[models]` and `[review]` in
`specjutsu.toml`, and the project's templates (`sj templates`). It SHALL say never to edit the
skills or agents that `sj update` writes under `.claude/` or `.agents/`, because `sj update`
replaces them or keeps a hand-edited copy frozen. A lesson about specjutsu's own skills or agents
SHALL become an issue-ready report (a title, what happened, the evidence, the suggested change),
and filing it SHALL need the user's yes.

#### Scenario: SKILL-087 Proposals go to principles, models, review and templates
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it names `principles.md` with `sj-principles`, `[models]`, `[review]` and `sj templates` as targets, and says never to edit the skills or agents `sj update` writes, giving the reason

#### Scenario: SKILL-088 A lesson about specjutsu's skills becomes an issue-ready report
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says a lesson about specjutsu's own skills or agents is written as a report with a title, what happened, the evidence and the suggested change, and is filed only on the user's yes

### Requirement: Retro proposals are applied only on the user's yes
The installed `sj-retro/SKILL.md` SHALL list the proposals to the user, numbered, each with its
evidence, and apply each one only after the user's yes for that proposal. Proposals left without
an answer SHALL stay recorded, unapplied, and the retro SHALL NOT hold up archiving or cleanup.

#### Scenario: SKILL-089 Each proposal waits for its own yes
- **WHEN** the installed `sj-retro/SKILL.md` is read
- **THEN** it says to apply a proposal only on the user's yes for that proposal, and that unanswered proposals stay recorded unapplied while archiving and cleanup go ahead
