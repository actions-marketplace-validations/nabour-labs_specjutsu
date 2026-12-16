## ADDED Requirements

### Requirement: sj spec new shows a new capability's prefix
`sj spec new <change> --capability <name>` SHALL accept a capability name, more than once,
and print `next <PREFIX>-<NNN>` for each one after the lines for prefixes in use, unless a
line for that prefix is already printed. The prefix SHALL be the one `sj ids` would give
that capability: its `[ids.prefixes]` entry, else its ASCII letters uppercased. When
another capability already uses that prefix, it SHALL create nothing and exit 2 naming
both capabilities and the prefix.

#### Scenario: SPEC-100 A new capability's prefix is shown
- **WHEN** `sj spec new add-crm --capability crm-auth` runs and no capability `crm-auth` exists
- **THEN** the output ends with `next CRMAUTH-001`

#### Scenario: SPEC-101 A configured prefix wins
- **WHEN** specjutsu.toml maps `crm-auth = "CRM"` under `[ids.prefixes]` and `sj spec new add-crm --capability crm-auth` runs
- **THEN** the output ends with `next CRM-001`

#### Scenario: SPEC-102 A prefix another capability uses is refused
- **WHEN** capability `auth` has AUTH-001 and `sj spec new add-x --capability au-th` runs
- **THEN** no change folder is created and it exits 2 with a message naming `au-th`, `auth` and prefix AUTH
