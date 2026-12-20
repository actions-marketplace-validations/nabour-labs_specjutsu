## ADDED Requirements

### Requirement: sj-orchestrate turns on Remote Control when it starts
The first step of `sj-orchestrate`'s start SHALL turn on Remote Control for its own session
(`set_remote_control` with `session_id` `self` and `enabled` true), before any other step. When the
tool is missing, or the app or the user refuses, the orchestrator SHALL tell the user in one line,
go on with the batch and not retry.

#### Scenario: SKILL-123 Remote Control comes on first
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** step 1 of its start section names `set_remote_control`, `self` and `enabled` true ahead of `git pull`, and says that if it is missing or refused to tell the user in one line, go on and not retry

### Requirement: A feature session asks once for the user's approval of its scenarios
The feature brief SHALL tell the session to ask for approval once, at the end of `sj-clarify` and
before it sends `clarified`, leaving `sj-propose`'s own approval step for then. The request SHALL
be a `QUESTION` with a short summary of the proposal and each scenario's ID, name, WHEN and THEN.
The session SHALL run `sj spec approve <change>` only when the answer quotes the user's yes. If
the scenarios change after approval, it SHALL ask again, marking what changed. A one-scenario fix
SHALL skip approval; a fix that grows past one scenario SHALL drop its `Size: small` line and ask
like a feature.

#### Scenario: SKILL-124 The brief asks for approval once, with the full scenarios
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it says to ask once, at the end of `sj-clarify` and before `clarified` and not in `sj-propose`, with a `QUESTION` giving a summary and each scenario's ID, name, WHEN and THEN; to run `sj spec approve <change>` only on the user's quoted yes; to ask again, marking what changed, if the scenarios change; and that a one-scenario fix skips it while one that grows drops `Size: small` and asks

### Requirement: The orchestrator takes every approval question to the user
The orchestrator SHALL take a feature session's approval question to the user every time and SHALL
show the user the scenarios as the session sent them, not its own summary. It SHALL NOT answer the
question from the specs or docs, and the start words SHALL NOT count as the yes.

#### Scenario: SKILL-125 Only the user approves, after seeing the scenarios
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** it says an approval question always goes to the user with the scenarios as sent, and that the start words are never that yes
