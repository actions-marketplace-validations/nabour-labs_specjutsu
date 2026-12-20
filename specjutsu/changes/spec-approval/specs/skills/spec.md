## ADDED Requirements

### Requirement: sj-propose and sj-clarify end with the user's approval
The shipped sj-propose and sj-clarify skills SHALL say that once `sj spec check <change>` reports
no `clarify` line, the agent shows the user the proposal and scenario list, asks whether they
approve it, and runs `sj spec approve <change>` only after the user says yes; that a change
marked `Size: small` or `Kind: bug` needs no approval; and that the agent never approves on its
own judgment.

#### Scenario: SKILL-101 sj-propose asks before it approves
- **WHEN** the shipped sj-propose SKILL.md is read
- **THEN** its check step names `sj spec approve <change>`, says to run it only after the user
  says yes, and says small and bug changes skip it

#### Scenario: SKILL-102 sj-clarify ends with approval
- **WHEN** the shipped sj-clarify SKILL.md is read
- **THEN** its last step says to ask the user to approve once `sj spec check` is clean and to
  run `sj spec approve <change>` on their yes

### Requirement: sj-apply works only on the approved specs
The shipped sj-apply skill SHALL say to run `sj status <change>` before the first task, and when
it shows `approval: changed`, or `approval: unapproved` in mode `strict`, to stop and ask the
user before any test or code is written; that a scenario must never be edited to make a test pass without
asking the user; and that after the user agrees to an edit the agent runs `sj spec approve
<change>`.

#### Scenario: SKILL-103 sj-apply stops on an unapproved or changed spec
- **WHEN** the shipped sj-apply SKILL.md is read
- **THEN** it says to stop and ask the user when `sj status` shows `approval: changed`, or
  `approval: unapproved` in strict mode, and names `sj spec approve <change>` as the step after
  the user's yes

### Requirement: The agent blocks name the approval step
The CLAUDE.md block that `sj init` writes SHALL have `approve` between `sj-clarify` and `sj-apply`
in its `Lifecycle:` line, and the AGENTS.md block `approve` between `clarify` and `tests` in
its; each block SHALL have a line saying to run `sj spec approve <change>` only after the user
agrees to the specs. Both blocks SHALL stay at most 1,200 bytes.

#### Scenario: SKILL-104 Both blocks put approval in the lifecycle
- **WHEN** the shipped `CLAUDE.block.md` and `AGENTS.block.md` are read
- **THEN** the CLAUDE.md lifecycle line has `sj-clarify → approve → sj-apply` and the
  AGENTS.md one `clarify → approve → tests`, each block has a line naming
  `sj spec approve <change>` and the user agreeing, and each is at most 1,200 bytes
