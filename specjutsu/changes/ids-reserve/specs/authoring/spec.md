## ADDED Requirements

### Requirement: sj spec new refuses a name open in another worktree
`sj spec new <change>` SHALL refuse a change name that is open in any worktree of the repository,
print `change <change> is already open in <worktree path>` and exit 1 without creating anything.

#### Scenario: SPEC-105 A name open in another worktree is refused
- **WHEN** a linked worktree at `../app-login` has the open change `add-login` and `sj spec new add-login` runs in the main worktree
- **THEN** it prints `change add-login is already open in ../app-login`, exits 1 and creates no folder
