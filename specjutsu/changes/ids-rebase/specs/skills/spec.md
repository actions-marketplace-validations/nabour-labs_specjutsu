## ADDED Requirements

### Requirement: sj-finish renumbers clashing IDs before it merges the default branch
The installed `sj-finish` skill SHALL tell the agent, before `sj verify`, to fetch, run
`sj ids rebase --base origin/<default branch>`, commit what it renumbered, and merge
`origin/<default branch>` into the branch, in that order. It SHALL say to archive only after
that merge. The `sj-finish` subagent's instructions SHALL tell it to run the same rebase when CI
or `sj verify` reports `id-taken` or `duplicate-id`.

#### Scenario: SKILL-068 sj-finish runs sj ids rebase before merging the default branch
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** before `sj verify` it says to fetch, run `sj ids rebase --base origin/<default branch>`,
  commit the renumber and merge `origin/<default branch>`, in that order

#### Scenario: SKILL-065 sj-finish archives after the branch is up to date
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** its archive step comes after the merge of `origin/<default branch>` and says so

#### Scenario: SKILL-066 The sj-finish subagent renumbers on an ID clash
- **WHEN** the `sj-finish` subagent's body in `.claude/agents/sj-finish.md` is read
- **THEN** it says to run `sj ids rebase --base origin/<default branch>` when CI or `sj verify`
  reports `id-taken` or `duplicate-id`

### Requirement: The agent blocks name sj ids rebase
The CLAUDE.md block and the AGENTS.md block that `sj init` writes SHALL each say that when two
branches take the same scenario ID, `sj ids rebase --base <default branch>` renumbers the
branch's copy.

#### Scenario: SKILL-069 Both blocks point at sj ids rebase
- **WHEN** the shipped `CLAUDE.block.md` and `AGENTS.block.md` are read
- **THEN** each has a line naming `sj ids rebase` and a scenario ID that another branch took
