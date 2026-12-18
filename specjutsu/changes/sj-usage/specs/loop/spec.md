## ADDED Requirements

### Requirement: sj usage reports the tokens a change cost
`sj usage` SHALL read the Claude Code session transcripts of this repository and print, for the
selected work, the API call count and the input, output, cache-write and cache-read tokens with
their sum, grouped by stage, by model and by task, each group ending in a `total` row. The main
conversation SHALL be the stage `main`; a subagent's stage SHALL be its agent type. An assistant
message SHALL be counted once, however many transcript lines repeat it. `sj usage` SHALL NOT print
any message text, and SHALL NOT report a dollar cost.

#### Scenario: LOOP-158 Totals per stage
- **WHEN** branch `feat/x` has a main session with two API calls (input 10/output 100/cache write 1,000/cache read 5,000 and 20/200/2,000/10,000) and an `sj-tests` subagent with one call (5/50/500/2,500), and the user runs `sj usage --branch feat/x`
- **THEN** the stage table shows `main 2 30 300 3000 15000 18330`, then `sj-tests 1 5 50 500 2500 3055`, then `total 3 35 350 3500 17500 21385`, in columns, and it exits 0

#### Scenario: LOOP-159 A message split over several lines counts once
- **WHEN** one assistant message with id `msg_1` and usage 10/100/1,000/5,000 is written on three transcript lines, and a forked session file repeats the same `msg_1` line
- **THEN** `sj usage` counts 1 call and 10/100/1,000/5,000 tokens for it

#### Scenario: LOOP-160 Totals per model
- **WHEN** the selected work has two calls on `claude-opus-5-5` and one on `claude-haiku-5-5`
- **THEN** the model table has one row per model, with 2 and 1 calls and each model's tokens, then a `total` row

#### Scenario: LOOP-161 Totals per task from the subagent's brief
- **WHEN** an `sj-tests` subagent's first prompt contains `specjutsu change: feat-x, task 2.1`, an `sj-review` subagent has none but was dispatched with the description `Review task 1.3`, and the main conversation also made calls
- **THEN** the task table shows rows `1.3`, `2.1` and `-` (the main conversation and any subagent with no task) in that order, then `total`

#### Scenario: LOOP-162 No message text is printed
- **WHEN** a transcript line's message text is `SECRET-PROMPT-TEXT` and the user runs `sj usage` and `sj usage --json`
- **THEN** neither output contains `SECRET-PROMPT-TEXT`

### Requirement: sj usage selects the work by change, branch, session and time
`sj usage` SHALL count an assistant message when its own `gitBranch` is one of the selected
branches or its session is one of the `--session` ids, and its time is at or after `--since` when
given. The branches SHALL be the `--branch` values plus, when a change is named, every
branch on which a transcript ran an `sj` command other than `sj usage` naming that change, or
dispatched a subagent whose brief names it, except the repository's default branch, `main`, `master` and `HEAD`. With no change,
no `--branch` and no `--session`, the branch SHALL be the current git branch. A subagent's messages
SHALL belong to the session that started it.

#### Scenario: LOOP-163 A change maps to the branches that worked on it
- **WHEN** a session on `claude/feat-x-1` ran `sj next feat-x`, another on `claude/feat-x-2` ran `sj task done feat-x 1.1`, a session on `main` ran `sj spec new feat-x`, and the user runs `sj usage feat-x`
- **THEN** it counts the messages on `claude/feat-x-1` and `claude/feat-x-2`, not those on `main`, and names both branches in its header

#### Scenario: LOOP-173 Only sj commands, not sj usage, tie a branch to a change
- **WHEN** a session on `claude/other` ran `sj usage feat-x` and `cargo build --bin sj && echo feat-x`, a session on `claude/feat-x-1` ran `cd app && sj next feat-x`, and the user runs `sj usage feat-x`
- **THEN** it counts the messages on `claude/feat-x-1` and none on `claude/other`

#### Scenario: LOOP-174 A subagent's brief ties its branch to the change
- **WHEN** no Bash command on `claude/wt-7` names `feat-x`, but an `sj-implement` subagent on `claude/wt-7` got a first prompt containing `specjutsu change: feat-x, task 1.1`, and the user runs `sj usage feat-x`
- **THEN** it counts the messages on `claude/wt-7`, the subagent's and its session's

#### Scenario: LOOP-164 An unknown change is an error
- **WHEN** no transcript of the repository ran an `sj` command naming `nope` and the user runs `sj usage nope`
- **THEN** it prints `error   no Claude Code session ran sj for change nope; pass --branch` on stderr and exits 1

#### Scenario: LOOP-165 Each message counts toward its own branch
- **WHEN** one session made 2 calls on branch `a` and then 3 calls on branch `b`, and the user runs `sj usage --branch b`
- **THEN** it counts 3 calls

#### Scenario: LOOP-166 Select by session, or'd with the branches
- **WHEN** sessions `s1` and `s2` both worked on branch `a`, `s1` started an `sj-review` subagent, session `s3` worked on branch `b`, and the user runs `sj usage --session s1`
- **THEN** it counts `s1`'s calls and its subagent's calls and none of `s2`'s or `s3`'s; and `sj usage --session s1 --branch b` counts `s1`'s, its subagent's and `s3`'s calls, and none of `s2`'s

#### Scenario: LOOP-167 The current branch by default
- **WHEN** the repository is on branch `feat/y`, transcripts hold calls on `feat/y` and on `main`, and the user runs `sj usage` with no change, branch or session
- **THEN** it counts only the calls on `feat/y`

#### Scenario: LOOP-168 Count from a time with --since
- **WHEN** one call is at 2026-12-01T10:00:00Z and another at 2026-12-01T12:00:00Z, both on branch `a`, and the user runs `sj usage --branch a --since 2026-12-01T11:00:00Z`
- **THEN** it counts 1 call, the later one

#### Scenario: LOOP-169 Nothing selected
- **WHEN** no transcript holds a call on branch `empty` and the user runs `sj usage --branch empty`
- **THEN** it prints `no usage recorded for the selected work` and exits 0

### Requirement: sj usage reads only this repository's transcripts
`sj usage` SHALL read transcripts from the `projects` folder of `$CLAUDE_CONFIG_DIR`, or of
`~/.claude` when it is unset, and only from the folders whose sessions ran in this repository's
working tree or one of its worktrees, as recorded in the transcript's `cwd`. A line it cannot
read SHALL be skipped and counted, with a warning on stderr; lines of kinds it does not use SHALL be
ignored.

#### Scenario: LOOP-170 Only this repository's folders
- **WHEN** the projects folder holds a folder for the repository at `/w/app`, one for its worktree at `/w/app/.claude/worktrees/t1`, and one for a sibling repository at `/w/app-bench` whose encoded name starts the same way, each with calls on branch `a`
- **THEN** `sj usage --branch a` counts the calls of the first two folders only

#### Scenario: LOOP-171 An unreadable line does not block the report
- **WHEN** a transcript holds 2 valid assistant lines, 1 line that is not JSON and 1 assistant line whose usage has a non-number `output_tokens`
- **THEN** `sj usage` reports the 2 valid calls, warns on stderr `skipped 2 unreadable transcript lines`, and exits 0

### Requirement: sj usage --json is a stable record for scripts
`sj usage --json` SHALL print one JSON object with `v` 1, `change` (or null), `branches`,
`sessions` (the session ids counted, sorted), `since` (or null), `total`, `stages`, `models`, `tasks`
and `skipped`. Each totals object SHALL hold `calls`, `input`, `output`, `cache_write`, `cache_read`
and `total`; each entry of `stages`, `models` and `tasks` SHALL add its key as `stage`, `model` or
`task`, in the same order as the text tables.

#### Scenario: LOOP-172 JSON report
- **WHEN** the user runs `sj usage --branch feat/x --json` over the transcripts of LOOP-158
- **THEN** stdout is one JSON object with `v` 1, `change` null, `branches` `["feat/x"]`, the main session id in `sessions`, `stages` holding `main` and `sj-tests` with the LOOP-158 numbers, `total.total` 21385 and `skipped` 0
