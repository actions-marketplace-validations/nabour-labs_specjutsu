## ADDED Requirements

### Requirement: sj-orchestrate turns on Remote Control when it starts
The first step of `sj-orchestrate`'s start SHALL turn on Remote Control for its own session
(`set_remote_control` with `session_id` `self` and `enabled` true), before any other step. When the
tool is missing, or the app or the user refuses, the orchestrator SHALL tell the user in one line,
go on with the batch and not retry.

#### Scenario: SKILL-123 Remote Control comes on first
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** step 1 of its start section names `set_remote_control`, `self` and `enabled` true, and says that if it is missing or refused to tell the user in one line, go on and not retry

### Requirement: Spec approval in a batch comes only from the user
The feature brief SHALL tell the session, once `sj spec check` is clean and before it sends
`clarified`, to ask for approval with a `QUESTION` that lists the change's scenarios, to run
`sj spec approve <change>` only when the answer quotes the user's yes, and to skip this on the fix
path. If the scenarios change after approval, it SHALL ask again the same way. The orchestrator
SHALL take an approval question to the user every time: it SHALL NOT answer it from the specs or
docs, and the start words SHALL NOT count as the yes.

#### Scenario: SKILL-124 The user approves each feature's scenarios
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `feature-brief.md` says, before `clarified`, to send a `QUESTION` listing the scenarios, to run `sj spec approve <change>` only on the user's quoted yes, to ask again if the scenarios change, and that a fix skips it; `SKILL.md` says an approval question always goes to the user and that the start words are not that yes
