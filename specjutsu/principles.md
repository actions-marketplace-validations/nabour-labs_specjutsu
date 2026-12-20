# Principles

specjutsu is a Rust CLI (binary `sj`) that reads this very folder: specjutsu is built with itself.
Every scenario name MUST start with a stable ID: `#### Scenario: TRACE-001 Short name`.
One prefix per capability (TRACE, GATE, LEDGER, RUN, CONF, IDS, SPEC, IMP, LOOP, ADAPT, SKILL, MIG, CI, AUDIT, DRIFT, DIST). Never reuse an ID.
Tests carry the ID in their name, e.g. `fn trace_001_short_name()`.
Must work on Windows, macOS and Linux. specjutsu never calls an LLM.

## Rules

### tasks

- Each task names the scenario IDs it covers
- Commit the failing test first (test(ID): red), then the code (feat(ID): green)

### pull requests

- A change's PR carries its spec and its implementation together. Don't open a spec-only PR.
  **Why:** the gate needs every added or modified scenario red on base and green on head, so a
  spec-only PR can't pass it (add-sj-retro, PR #217, gate at 06e8bb54).

### tests

- A skill-text test asserts the exact phrase of each THEN clause, never a substring that the
  item's other required words already contain (`"pr"` inside "approved").
  **Why:** such a test passes after the clause is deleted (add-sj-retro task 1.5, a23dfbed).

## Amendments

- 2026-12-20: added "pull requests" and the skill-text rule under "tests" (add-sj-retro retro).
