# Design: feedback-small-gaps

## Context

`run::suite::match_cases` joins JUnit cases to traced tests and aggregates every case of a
parametrised test into one result (RUN-011). Untraced cases are kept and counted. So the
only gap between `sj test` and the runner's own total is the folded cases.

## Goals / Non-Goals

- Goal: the summary says what it counted when it differs from the runner.
- Goal: show a new capability's prefix before any scenario is written.
- Non-goal: counting each `.each` case separately; the ledger and gate need one result per
  traced test.
- Non-goal: generating `.agents/rules/` for Antigravity (documented instead; see Risks).

## Decisions

- **Count cases in the join.** `Joined` gets `cases`: the number of runner cases folded into
  it (1 for loose cases). `TestRun.cases` sums them over non-Cargo suites and adds Cargo's
  results one each. The note is printed only when `cases` exceeds passed+failed+ignored.
  Rejected: a separate "not linked to a scenario" count — untraced tests are already
  counted, so it would not explain the difference.
- **`--capability` on `sj spec new`, not a new command.** It is printed where users already
  look for next IDs. The prefix comes from `ids::effective_prefixes` + `ids::prefix_for`, and
  the clash check from `ids::check_prefix_free`, the same code `sj ids` and `sj spec infer`
  use. Rejected: printing the 4-letter `suggest_prefixes` form, which `sj ids` doesn't use.
- **The clash check runs before the folder is created**, so a refusal leaves nothing behind.
  A capability name with no letters (`--capability 123`) is refused the same way, with the
  message `sj ids` gives for it; it reuses that existing rule, so it has no scenario of its own.

## Risks / Trade-offs

- Antigravity may or may not load `AGENTS.md` depending on its version; one user added an
  `.agents/rules/` file. The docs say how to add one; generating it is left as a follow-up
  because the rule file's format isn't checked against a real sample.
