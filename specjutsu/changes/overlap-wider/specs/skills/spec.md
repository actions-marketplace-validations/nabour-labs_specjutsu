## ADDED Requirements

### Requirement: sj-orchestrate checks a feature's expected files with sj before it starts
Before starting a feature, `sj-orchestrate` SHALL run `sj status --worktrees` with `--planned
<glob>` for each expected file and hold the feature while an `overlap planned` line names a running
feature. It SHALL compare the expected files itself with running features that have no change yet.
A `shared` line SHALL NOT hold a feature, then or before `sj-apply`.

#### Scenario: SKILL-129 The start check uses --planned
- **WHEN** the installed `sj-orchestrate/SKILL.md` is read
- **THEN** its "Starting a feature" section says to run `sj status --worktrees --planned <glob>` and hold on an `overlap planned` line, to compare expected files itself with running features that have no change yet, and that a `shared` line holds nothing
