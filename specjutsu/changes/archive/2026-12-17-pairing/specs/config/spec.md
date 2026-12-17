## ADDED Requirements

### Requirement: The project file sets the apply pairing
`specjutsu.toml` SHALL accept an `[apply]` table with one key, `pairing`, whose value is
`split`, `single` or `auto`. Any other value, or any other key in the table, SHALL be a config
error that names what it got and what it knows.

#### Scenario: CONF-074 A bad pairing is refused
- **WHEN** `specjutsu.toml` has `[apply]` with `pairing = "both"` and `sj next` runs, and then again with `pairng = "single"` in its place
- **THEN** the first exits 2 naming `both`, `split`, `single` and `auto`, and the second exits 2 naming the unknown key `pairng`
