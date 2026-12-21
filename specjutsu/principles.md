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

## Principles

### P1. Formatted before every commit
Run `cargo fmt` before every commit, red commits included. No commit's only change is formatting
a file an earlier commit on the same branch added.

**Why:** unformatted red commits needed follow-up `cargo fmt` commits on #204 and #210, and one
reached CI unformatted on #215.

### P2. Windows file behaviour has a scenario
Code that locks, renames or deletes files names its Windows behaviour in a scenario (a file
another process holds open, a delete that is still pending), and its review checks the Windows
path.

**Why:** Windows refuses or delays these operations where macOS and Linux don't. On #204 three
lock fixes for Windows followed a CI failure, after review had approved the code.

### P3. Docs show what the binary does
A docs task runs every command and example it shows against the built `sj` and checks each
link. A docs task that documents a new flag, setting or output line gets its own review.

**Why:** on #216 the unreviewed docs tasks said `--planned` printed less than it does, and linked
to the wrong heading. Only the final review caught them.

### P4. A change's PR carries its spec and its implementation
Don't open a spec-only PR. The spec, its tests and its code land in one PR.

**Why:** the gate needs every added or modified scenario red on base and green on head, so the
spec-only #217 failed it with 13 problems at 06e8bb54 and had to be implemented first.

### P5. Skill-text tests assert each THEN clause's exact phrase
A test of a skill's text asserts the words of each THEN clause, never a substring that the
item's other required words already contain (`"pr"` inside "approved").

**Why:** on #217 the SKILL-112 test still passed with the follow-up PR clause deleted; the task
review caught it (a23dfbed).

## Amendments

- 2026-12-20: added P1, P2 and P3 (from the orchestrator work's retro).
- 2026-12-20: added P4 and P5 (from the add-sj-retro retro).
