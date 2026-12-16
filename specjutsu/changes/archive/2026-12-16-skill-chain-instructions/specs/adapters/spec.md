## ADDED Requirements

### Requirement: The instructions blocks state the skill chain's order
The CLAUDE.md block SHALL have a line starting `Lifecycle:` that names `sj-explore`,
`sj-propose`, `sj-clarify`, `sj-apply`, `sj-review` and `sj-finish` in that order, with the
`sj-apply` stages `tests → implement → review` after it, and a line naming the side skills
`sj-verify`, `sj-debug`, `sj-principles` and `sj-onboard`. The AGENTS.md block SHALL have a
line starting `Lifecycle:` that names the stages `explore`, `propose`, `clarify`, `tests`,
`implement`, `review`, `verify` and `finish` in that order and names no `sj-` skill. Both
blocks SHALL stay at most 1,200 bytes.

#### Scenario: ADAPT-086 The CLAUDE.md block gives the chain in order
- **WHEN** `sj init --agents claude` runs in an empty repository
- **THEN** the CLAUDE.md block has a line starting `Lifecycle:` in which `sj-explore`, `sj-propose`, `sj-clarify`, `sj-apply`, `tests → implement → review`, `sj-review` and `sj-finish` appear in that order, another line names `sj-verify`, `sj-debug`, `sj-principles` and `sj-onboard`, and the block is at most 1,200 bytes

#### Scenario: ADAPT-087 The AGENTS.md block gives the chain as stages
- **WHEN** `sj init --agents agents-md` runs in an empty repository
- **THEN** the AGENTS.md block has a line starting `Lifecycle:` in which `explore`, `propose`, `clarify`, `tests`, `implement`, `review`, `verify` and `finish` appear in that order, the block contains no `sj-` followed by a letter, and it is at most 1,200 bytes
