## ADDED Requirements

### Requirement: sj-orchestrate reserves each feature's scenario IDs before it starts
Before starting a feature, `sj-orchestrate` SHALL reserve scenario numbers for it with
`sj ids reserve <feature> <PREFIX> <n>` for each capability the feature is expected to touch, and
fill the reserved ranges into the brief. `feature-brief.md` SHALL tell the feature session to use
those IDs and to send a `QUESTION` before taking an ID outside them. After "Feature done" the
orchestrator SHALL run `sj ids release <feature>`.

#### Scenario: SKILL-094 Reserved IDs go in the brief and are released when done
- **WHEN** the installed `sj-orchestrate/SKILL.md` and `sj-orchestrate/feature-brief.md` are read
- **THEN** `SKILL.md` names `sj ids reserve` before `start_session` and `sj ids release` in "Feature done", and `feature-brief.md` has a reserved-IDs line and says to send a `QUESTION` before using an ID outside it
