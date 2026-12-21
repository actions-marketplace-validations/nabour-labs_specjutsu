# Tasks

<!--
One checkbox line per task, grouped under numbered headings. Each task names the scenario
IDs it covers in parentheses, for example (AUTH-005) or (AUTH-005..007). A task that covers
no scenario says why: (no-scenario: docs). A group may have a `Files:` line of
comma-separated globs directly under its heading; `sj watch` flags edits outside them.

A task that edits a shipped skill under crates/sj-adapters/assets/skills/<skill>/ also lists
skills/<skill>/**, .claude/skills/<skill>/** and .agents/skills/<skill>/** in `Files:`: this
repo checks in its own installed copies, and CI fails when `sj update --dry-run` would change
them. Run `cargo build -p specjutsu` before `sj update` so it sees the new text.
-->
