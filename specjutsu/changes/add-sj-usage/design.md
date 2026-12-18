## Context

`sj gain` (LOOP-027..029) reports bytes saved by the loop commands, from
`.specjutsu/ledger/gain.jsonl`. There is no token count anywhere in specjutsu, and specjutsu
never calls an LLM (principles.md), so it cannot measure tokens itself.

Claude Code writes one JSON object per line to `~/.claude/projects/<cwd-slug>/<session>.jsonl`,
and subagent runs to `<cwd-slug>/<session>/subagents/*.jsonl`. Each assistant record carries
`gitBranch`, `cwd`, `sessionId`, `timestamp`, `message.id`, `message.model` and
`message.usage` with `input_tokens`, `cache_creation_input_tokens`,
`cache_read_input_tokens` and `output_tokens`. A worktree has its own `<cwd-slug>` folder, so
a feature's sessions are spread over several folders but share the branch.

## Goals / Non-Goals

**Goals:**
- Tokens per branch (or session), subagents included, for the orchestrator to record before a
  session is archived, and for anyone comparing model settings.
- Tokens are the primary figure. Dollars are optional and come only from the user.

**Non-Goals:**
- Other agent tools' transcripts. Codex, Gemini and the rest store usage differently or not at
  all; a later change can add readers behind the same output.
- Storing usage in the ledger or the change folder. `sj usage` only reads; the orchestrator
  puts its output in the batch report.
- Shipping or updating a price list.

## Decisions

- **A CLI command, not a script in the skill.** The user chose this. It is testable with
  fixture transcripts, works outside the orchestrator, and keeps the skill short. Rejected: a
  reference script in `sj-orchestrate`, which would be untested and Claude-only.
- **Group by `gitBranch`, not by folder.** Branch is the one key a feature's sessions share
  across the main checkout, its worktree and its subagents. Rejected: `cwd`, which differs per
  worktree and is reused after a worktree is removed. `--session` covers the case where one
  session moved between branches.
- **Scan every project folder.** The branch filter makes this safe, and it is the only way to
  find a worktree's sessions without knowing its path. A branch name reused in another
  repository would be counted too; the `total` line names the session count, so a surprise is
  visible. Rejected: filtering by repository, because `cwd` of a removed worktree no longer
  resolves to its repository.
- **Dedupe by `message.id`.** Claude Code writes one record per content block of one response,
  each carrying the full usage. Without deduping, output tokens are counted two to four times.
  When `message.id` is missing, each record counts once.
- **Prices in a user file, per million tokens, four fields.** Matches how prices are published
  and keeps specjutsu free of numbers that go stale. Default path `.specjutsu/prices.toml` is
  already untracked. A missing model is shown as `$?` with a partial total rather than
  guessed. Rejected: a `[usage]` table in `specjutsu.toml`, which is committed and shared,
  while prices depend on each user's plan.
- **`[assumed]` on the parsing scenarios.** The transcript format is Claude Code's, not
  documented as stable. LOOP-160 and LOOP-161 are tested against fixtures written from a real
  transcript sample; once a sample is saved as a fixture they lose the marker.

## Risks / Trade-offs

- [Claude Code changes the transcript format] → Unknown fields are ignored, unreadable lines
  are counted as `skipped`, and the `[assumed]` marker flags the contract in `sj verify`.
- [Large transcript folders are slow to scan] → Records are filtered by a substring check on
  the branch before JSON parsing; `--since` skips files whose modification time is older.
- [Subscription users see dollars that do not match their bill] → Dollars appear only with a
  price file the user wrote, and the docs say they are list-price estimates.
