## ADDED Requirements

### Requirement: sj usage reports the tokens a branch's sessions spent
`sj usage` SHALL read every Claude Code transcript under `<dir>/projects/`, where `<dir>` is
`--transcripts <dir>`, else `$CLAUDE_CONFIG_DIR`, else `~/.claude`, including the subagent
transcripts under `<session>/subagents/`. It SHALL count each assistant record whose
`gitBranch` is one of the `--branch <name>` values (repeatable; default the current branch),
or whose `sessionId` is a `--session <id>` value, at or after `--since <RFC 3339 timestamp>`
when given. One API response is written as several records with the same `message.id`, and
SHALL be counted once. It SHALL print one line per model with its input, cache write, cache
read and output tokens, then a `total` line with the same columns and the number of sessions
and subagent transcripts counted. A line that is not valid JSON SHALL be skipped and counted.
With no matching record it SHALL print `no usage for <branches>` and exit 0.

#### Scenario: LOOP-160 [assumed] Tokens per model for one branch, subagents included
- **WHEN** the transcripts hold a session on branch `spec/a` with one `claude-opus-5-5` response (input 10, cache write 1000, cache read 5000, output 200), a subagent transcript of that session with one `claude-sonnet-5-5` response (input 4, cache write 0, cache read 800, output 50), and a session on branch `main`, and the user runs `sj usage --branch spec/a --transcripts <dir>`
- **THEN** it prints `claude-opus-5-5 10 1000 5000 200`, `claude-sonnet-5-5 4 0 800 50` and `total 14 1000 5800 250 (1 session, 1 subagent)` in columns, nothing from `main`, and exits 0

#### Scenario: LOOP-161 [assumed] One response written as several records counts once
- **WHEN** a transcript holds three records with `message.id` `msg_1`, each with output 300, one for each content block of that response
- **THEN** `sj usage` counts output 300 for `msg_1`, not 900

#### Scenario: LOOP-162 Several branches, a session, a start time and bad lines
- **WHEN** the user runs `sj usage --branch spec/a --branch spec/b --since 2026-12-01T00:00:00Z`, the transcripts hold responses on both branches before and after that time, and one line is not valid JSON
- **THEN** only the responses on `spec/a` or `spec/b` at or after that time are counted, and the output ends with `skipped 1 unreadable line`

#### Scenario: LOOP-163 No matching usage is not an error
- **WHEN** no transcript record has branch `spec/none` and the user runs `sj usage --branch spec/none`
- **THEN** it prints `no usage for spec/none` and exits 0

### Requirement: sj usage prices tokens only from the user's price file
`sj usage` SHALL print dollars only when a price file is given with `--prices <file>` or
exists at `.specjutsu/prices.toml`. The file SHALL hold one `[models."<model>"]` table per
model with `input`, `cache_write`, `cache_read` and `output` prices in dollars per million
tokens. Each model line and the `total` line SHALL then end with the cost to two decimals. A
model the file does not price SHALL show `$?`, the total SHALL be marked as partial, and one
`no price for <model>` line SHALL follow. specjutsu SHALL ship no prices. `sj usage --json`
SHALL print the same data as one JSON object, with `cost` null where there is no price.

#### Scenario: LOOP-164 Dollars come from the price file, a missing model is named
- **WHEN** the usage of LOOP-160 is reported with `--prices p.toml`, which prices `claude-opus-5-5` at input 5, cache_write 6.25, cache_read 0.5 and output 25 dollars per million tokens and has no entry for `claude-sonnet-5-5`
- **THEN** the opus line ends with `$0.01` ($0.0138 rounded to cents), the sonnet line ends with `$?`, the total line ends with `$0.01 (partial)`, and the output has `no price for claude-sonnet-5-5`

#### Scenario: LOOP-165 No price file prints tokens only
- **WHEN** there is no `--prices` flag and no `.specjutsu/prices.toml`
- **THEN** `sj usage` prints no `$` anywhere, and `sj usage --json` has `cost` null on every model and on the total

#### Scenario: LOOP-166 JSON for a harness
- **WHEN** the user runs `sj usage --branch spec/a --json` over the transcripts of LOOP-160
- **THEN** stdout is one JSON object with a `models` array of two objects, each with `model`, `input`, `cache_write`, `cache_read`, `output` and `cost`, a `total` object with the same fields plus `sessions` 1 and `subagents` 1, `branches` `["spec/a"]` and `skipped` 0
