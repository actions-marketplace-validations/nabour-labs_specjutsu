## ADDED Requirements

### Requirement: sj-orchestrate switches its own session to the configured model
The installed `sj-orchestrate` skill SHALL name its reference `model.md` in its start step, to be
read and followed when `[orchestrate]` sets `model`, `effort`, `feature_model` or
`feature_effort`. `model.md` SHALL say that with none of the four set the orchestrator changes no
model or effort. It SHALL tell the orchestrator, once at start and before it starts a feature, to
read its own session's model and effort and, where `model` or `effort` differs, to switch its own
session with `set_session_model` or `set_session_effort` and `self`, which the app asks the user
to confirm. When the user says no or the app refuses, the orchestrator SHALL tell the user in one
line which model the batch runs on and carry on, without retrying or asking again. It SHALL NOT
check again on later wakes, so a model the user picks during a batch stays. A resume in a new
orchestrator session SHALL count as a start.

#### Scenario: SKILL-118 The start step names model.md
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its start step names `model.md` for an `[orchestrate]` that sets a model or an effort

#### Scenario: SKILL-119 The orchestrator switches its own session once, at start
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it names `model`, `effort`, `set_session_model`, `set_session_effort` and `self`, says the app asks the user to confirm, that the check runs once at start and not on later wakes, and that with none of the four keys set nothing changes

#### Scenario: SKILL-120 A refused switch does not stop the batch
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it says that when the user says no or the app refuses a switch, the orchestrator tells the user in one line and carries on, and does not retry or ask again

### Requirement: Feature sessions run on the configured feature model
With `feature_model` or `feature_effort` set, `model.md` SHALL tell the orchestrator to fill the
brief's start line with `on go` and, when the session that `start_session` started reports
`STATUS <feature> started`, to set that session's model and effort with `set_session_model` and
`set_session_effort` and then send it go. It SHALL NOT send go before that message arrives,
because go that lands in the session's first turn would start the chain on the old model. The
same SHALL hold for a session the user started from a card and, on a resume, for a feature the
batch record still shows at `started`. A refused switch SHALL be reported to the user in one line
and go SHALL still be sent. With neither key set the start line SHALL be `now` and the
orchestrator SHALL set no feature session's model. `feature-brief.md` SHALL have a start line the
orchestrator fills with `now` or `on go`, whose placeholder says it is `now` unless `model.md`
says `on go`, since `model.md` is read only when a key is set. It SHALL tell a session started
`on go` to send `STATUS <feature> started`, end its turn and start the chain only when the
orchestrator sends go, because a model change applies from a session's next turn.

#### Scenario: SKILL-121 The orchestrator sets a feature session's model before its go
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** under `feature_model` or `feature_effort` it says to fill the brief's start line with `on go`, names `set_session_model` and `set_session_effort` after `start_session` and before sending go, says go is sent even when a switch is refused, and says that with neither key the start line is `now`

#### Scenario: SKILL-122 A feature started on go waits for it
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** it has a start line naming `now` and `on go`, and says that on go the session sends `STATUS <feature> started`, ends its turn and starts the chain when the orchestrator sends go

#### Scenario: SKILL-126 Go waits for the feature's started message
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it says the orchestrator sets a feature session's model and effort and sends go when the session's `STATUS <feature> started` arrives and not before, and that this also holds for a session the user started from a card

#### Scenario: SKILL-127 The brief's start line is now unless model.md says on go
- **WHEN** the installed `sj-orchestrate/feature-brief.md` is read
- **THEN** the placeholder of its start line says `now` unless `model.md` says `on go`

#### Scenario: SKILL-128 A resume applies the models again
- **WHEN** the installed `sj-orchestrate/model.md` is read
- **THEN** it says a resume in a new session is a start, and that on a resume a feature the batch record shows at `started` gets its model set and its go
