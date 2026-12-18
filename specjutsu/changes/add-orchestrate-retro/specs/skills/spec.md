## ADDED Requirements

### Requirement: sj-orchestrate runs a retro before it records usage and archives
The installed `sj-orchestrate` skill SHALL name its reference `retro.md`, and SHALL run the retro
for each merged feature after the merge and before `sj usage` is recorded and the session is
archived.

#### Scenario: SKILL-085 The retro comes between the merge and the usage record
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it names `retro.md`, and the retro step appears after merging and before `sj usage` and archiving the session

### Requirement: The retro reads the feature's evidence
The installed `sj-orchestrate/retro.md` SHALL tell the agent to read, for the feature's change:
`sj ledger` (scenarios red more than once, or green without a red), the review rounds (the
`fix(<ID>)` commits and each `CHANGES_REQUESTED` verdict, and tasks that reached
`max_rounds`), the subagent statuses `BLOCKED`, `NEEDS_CONTEXT` and `DONE_WITH_CONCERNS`, the
questions `sj-clarify` asked, the feature's `QUESTION`, `BLOCKED` and `STATUS <feature> note:`
messages in the batch record, and the feature session's last report. It SHALL turn each finding
into one improvement with the evidence it rests on.

#### Scenario: SKILL-086 The retro names its inputs
- **WHEN** the installed `sj-orchestrate/retro.md` is read
- **THEN** it names `sj ledger`, `fix(<ID>)` commits, `CHANGES_REQUESTED`, `max_rounds`, `BLOCKED`, `NEEDS_CONTEXT`, `DONE_WITH_CONCERNS`, `sj-clarify` questions, the `QUESTION`, `BLOCKED` and `note:` messages in the batch record and the feature session's last report, and says each proposal cites its evidence

### Requirement: Retro proposals target what the project owns
The installed `sj-orchestrate/retro.md` SHALL send proposals only to project-owned things:
`<spec_root>/principles.md` through `sj-principles`, `[models]` and `[review]` in
`specjutsu.toml`, and the project's templates (`sj templates`). It SHALL say never to edit the
skills or agents that `sj update` writes under `.claude/` or `.agents/`, because `sj update`
replaces them or keeps a hand-edited copy frozen. A lesson about specjutsu's own skills or agents
SHALL become an issue-ready report in the batch record (a title, what happened, the evidence,
the suggested change), and filing it SHALL need the user's yes.

#### Scenario: SKILL-087 Proposals go to principles, models, review and templates
- **WHEN** the installed `sj-orchestrate/retro.md` is read
- **THEN** it names `principles.md` with `sj-principles`, `[models]`, `[review]` and `sj templates` as targets, and says never to edit the skills or agents `sj update` writes, giving the reason

#### Scenario: SKILL-088 A lesson about specjutsu's skills becomes an issue-ready report
- **WHEN** the installed `sj-orchestrate/retro.md` is read
- **THEN** it says a lesson about specjutsu's own skills or agents is written to the batch record as a report with a title, what happened, the evidence and the suggested change, and is filed only on the user's yes

### Requirement: Retro proposals are applied only on the user's yes
The installed `sj-orchestrate/retro.md` SHALL list the proposals to the user and apply each one
only after the user's yes for that proposal. Proposals left without an answer SHALL stay listed
in the batch record, unapplied, and the feature SHALL still be archived.

#### Scenario: SKILL-089 Each proposal waits for its own yes
- **WHEN** the installed `sj-orchestrate/retro.md` is read
- **THEN** it says to apply a proposal only on the user's yes for that proposal, and that unanswered proposals stay in the batch record unapplied while archiving goes ahead
