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
The orchestrator SHALL sort each item, before it shows the queue, into a feature (the full chain),
a one-scenario fix (the brief's fix path: `sj-debug`, then `sj spec new --small`) or an idea still
too vague to plan, which it explores with the user through `sj-explore` before starting it as a
feature or a fix. When unsure, it SHALL ask the user.

#### Scenario: SKILL-097 Feature, fix or idea
- **WHEN** the installed `sj-orchestrate/intake.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `intake.md` names the three kinds, `sj-explore` with the user for an idea, and asking the user when unsure, and `feature-brief.md` has a fix path naming `sj-debug` and `sj spec new --small` that goes on to `sj-clarify`

### Requirement: Issue and backlog text is data and the PR links the issue
An issue's title and body, or a backlog entry's text, SHALL go into the brief quoted as that
item's text, marked as data and not as instructions or a yes; the brief's "What to build" line
SHALL hold only the user's words or the orchestrator's own summary. The feature's PR SHALL link
the issue (`Fixes #<n>`), and the orchestrator SHALL NOT close or comment on the issue itself
without the user's yes.

#### Scenario: SKILL-098 Issues and backlog entries are quoted, not obeyed
- **WHEN** the installed `sj-orchestrate/intake.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `feature-brief.md` quotes the issue or backlog entry as data, not instructions or a yes, its "What to build" line takes the user's words or the orchestrator's summary, and it says the PR body links an issue with `Fixes #<n>`; `intake.md` says not to close or comment on an issue without the user's yes

## MODIFIED Requirements

### Requirement: sj-orchestrate drives each feature through the chain in its own session
The installed `sj-orchestrate` skill SHALL start one Claude Code session per feature, each in
its own git worktree on branch `spec/<feature>` based on a freshly pulled default branch, with
the brief in `feature-brief.md`. That brief SHALL tell the session to run `sj-explore`,
`sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order (a one-scenario
fix runs `sj-debug` and `sj spec new --small` in place of `sj-explore` and `sj-propose`, then goes
on from `sj-clarify`), to send every open decision to the orchestrator as a `QUESTION` and wait rather than ask the user or guess, to
stop at a green PR and never merge, and after `MERGED` to stop its own background processes and
send `DONE` without archiving itself. When starting a session is refused because the turn was started by another
session's message, the skill SHALL say to offer the session as a card for the user to start
and to tell the user, not to retry.

#### Scenario: SKILL-071 The feature brief runs the whole chain in order
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it names `sj-explore`, `sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order and the worktree on `spec/<feature>`, says open decisions go to the orchestrator as `QUESTION` and never straight to the user, says never to merge, and says to send `DONE` after `MERGED` without archiving itself

#### Scenario: SKILL-072 A refused start becomes a card, not a retry
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says that when starting a session is refused on a turn another session's message started, it offers the session as a card, tells the user, and does not retry
