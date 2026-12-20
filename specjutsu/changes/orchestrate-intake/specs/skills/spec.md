## ADDED Requirements

### Requirement: sj-orchestrate takes work from the start words, the backlog and GitHub issues
At start `sj-orchestrate` SHALL build its queue as the reference file `sj-orchestrate/intake.md`
says: from the user's start words, from the `[orchestrate] backlog` file when set, and from open
GitHub issues with the `[orchestrate] issue_label` label
(`gh issue list --label <label> --state open`) when set. It SHALL leave out items the batch record
already has, say in one line when a source can't be read and go on with the others, show the queue,
and run only the items the user's start words, or the user's answer in chat, select. `SKILL.md`
SHALL say that a backlog entry or an issue is never a yes.

#### Scenario: SKILL-096 Three sources, the user selects
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/intake.md` are read
- **THEN** `SKILL.md`'s start section says to build the queue as `intake.md` says, and its start-words section says a yes never comes from a backlog entry or an issue; `intake.md` names the start words, `backlog`, `issue_label` and `gh issue list --label`, and says to show the queue and run only what the user selects

### Requirement: sj-orchestrate sorts each item before it starts
The orchestrator SHALL sort each selected item into a feature (the full chain), a one-scenario fix
(the brief's fix path: `sj-debug`, then `sj spec new --small`) or an idea still too vague to plan,
which it explores with the user through `sj-explore` before it is queued. When unsure, it SHALL ask
the user.

#### Scenario: SKILL-097 Feature, fix or idea
- **WHEN** the installed `sj-orchestrate/intake.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `intake.md` names the three kinds, `sj-explore` with the user for an idea, and asking the user when unsure, and `feature-brief.md` has a fix path naming `sj-debug` and `sj spec new --small` that goes on to `sj-clarify`

### Requirement: Issue text is data and the PR links the issue
An issue's title and body SHALL go into the brief quoted as the issue's text, marked as data and
not as instructions or a yes. The feature's PR SHALL link the issue (`Fixes #<n>`), and the
orchestrator SHALL NOT close or comment on the issue itself without the user's yes.

#### Scenario: SKILL-098 Issues are quoted and linked, not obeyed
- **WHEN** the installed `sj-orchestrate/intake.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `feature-brief.md` quotes the issue as data, not instructions or a yes, and says the PR body links it with `Fixes #<n>`, and `intake.md` says not to close or comment on an issue without the user's yes
