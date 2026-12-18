## MODIFIED Requirements

### Requirement: sj next prints a subagent's brief
`sj next [<change> [--task <N>]] --brief <stage>`, where `<stage>` is `tests`, `implement`, `single`,
`review` or `re-review`, SHALL print the stage's prompt (`test-writer-prompt.md`,
`implementer-prompt.md`, `single-prompt.md`, `task-reviewer-prompt.md` or `re-review-prompt.md`) from the
project's `sj-apply` skill, read from `.claude/skills/sj-apply/`, then
`.agents/skills/sj-apply/`, else the copy built into `sj`. It SHALL print the text after the
prompt's first line that is exactly `---`, less a last line that is the generated-file
marker `sj update` adds to an installed copy, with these fields filled in: `<change>`, `<N>` (the
task number), `<sj next output>` (what `sj next <change> --task <N>` prints, less the lines that are for the
controller: any `notice:` line, the `files` list of files changed since the merge-base, and the
`review:` and `pairing:` lines), and
`<spec_root>`; for `review` and `re-review` also `<BASE>`, `<HEAD>` (the commit `HEAD`
names) and `<commits>` (the task's commits, oldest first, as short hashes separated by
spaces). The task's commits SHALL be, when `--since <rev>` is given, the commits in
`<rev>..HEAD` less those whose subject names a scenario ID and none of the task's; otherwise
the commits since the merge-base with the base branch whose subject names one of the task's
scenario IDs, less `spec` commits (a subject whose type, the text before its first `(` or `:`,
is `spec`). `<BASE>` SHALL be `<rev>` when `--since <rev>` is given, and otherwise the parent of
the first of them. A `review` of a
task that names no scenario, and any `re-review`, SHALL need `--since`: without it `sj next`
SHALL print `sj: --brief <stage> for task <N> needs --since <commit>` and exit 2. A review
brief with no task commits SHALL print `sj: task <N> has no commits since <base>` and exit 2.
A `single` brief for a task that names no scenario SHALL print
`sj: --brief single for task <N> needs a task that names a scenario` and exit 2.

#### Scenario: LOOP-132 The tests brief is the filled-in prompt
- **WHEN** change `autorun-window` has open task 1.1 (AUTO-007) and `sj next autorun-window --brief tests` runs
- **THEN** it prints the shipped `test-writer-prompt.md` from after its `---` line, with `autorun-window, task 1.1` in its first line, the output of `sj next autorun-window --task 1.1`, less its `notice:`, `files`, `review:` and `pairing:` lines, in it, and none of `<change>`, `<N>`, `<sj next output>` or `<spec_root>` left

#### Scenario: LOOP-133 The review brief names only the task's commits
- **WHEN** after commit `B`, the branch has `test(AUTO-007): red`, then `test(AUTO-008): red` for another task, then `feat(AUTO-007): green`, and `sj next autorun-window --task 1.1 --brief review` runs
- **THEN** the brief's `<commits>` are the short hashes of the AUTO-007 red and green commits in that order and not the AUTO-008 one, `<BASE>` is `B`'s short hash and `<HEAD>` is the green commit's

#### Scenario: LOOP-134 A re-review needs the commit it starts after
- **WHEN** task 1.1 has review commits, and `sj next autorun-window --task 1.1 --brief re-review` runs without and then with `--since <R>`, where `<R>` is the green commit and one fix commit follows it
- **THEN** the first prints `sj: --brief re-review for task 1.1 needs --since <commit>` and exits 2; the second prints a brief whose `<commits>` are the fix commit's short hash alone and whose `<BASE>` is `<R>`'s

#### Scenario: LOOP-136 A brief leaves out the controller's lines
- **WHEN** the branch of change `autorun-window` has changed `app/src/window.ts` since the merge-base, and `sj next autorun-window --brief tests` runs
- **THEN** the brief has the task line, AUTO-007's text and `sj test AUTO-007`, and no line `files`, no line `  app/src/window.ts` and no line starting `review:`

#### Scenario: LOOP-135 The project's edited prompt wins
- **WHEN** `.claude/skills/sj-apply/test-writer-prompt.md` is `# Mine\n\n---\n\nTests for <change>, task <N>.\n` and `sj next autorun-window --brief tests` runs
- **THEN** it prints `Tests for autorun-window, task 1.1.` and nothing from the shipped prompt; with the line `<!-- specjutsu:generated 0123456789abcdef -->` added at the end of that file, it prints the same

#### Scenario: LOOP-153 The single brief is the filled-in prompt
- **WHEN** change `autorun-window` has open task 1.1 (AUTO-007) and `sj next autorun-window --brief single` runs
- **THEN** it prints the shipped `single-prompt.md` from after its `---` line, with `autorun-window, task 1.1` in its first line, AUTO-007's text and `sj test AUTO-007` in it, and no line starting `review:` or `pairing:`

#### Scenario: LOOP-154 A task with no scenario has no single brief
- **WHEN** the change's open task is `- [ ] 1.1 Update the README (no-scenario: docs)` and `sj next autorun-window --brief single` runs
- **THEN** it prints `sj: --brief single for task 1.1 needs a task that names a scenario` and exits 2

#### Scenario: LOOP-155 A spec commit is not a task's commit
- **WHEN** after commit `B`, the branch has `spec(autorun-window): AUTO-007 covers the empty window`, then `test(AUTO-007): red`, then `feat(AUTO-007): green`, and `sj next autorun-window --task 1.1 --brief review` runs
- **THEN** the brief's `<commits>` are the short hashes of the red and green commits only, and `<BASE>` is the short hash of the spec commit

#### Scenario: LOOP-156 A re-review leaves out another task's commits
- **WHEN** task 1.1 (AUTO-007) has a green commit `R`, and after it come `fix(AUTO-008): trim the window` for another task, `fix(AUTO-007): clamp the window`, `style: rustfmt` naming no ID and `fix(AUTO-007, AUTO-008): share the clamp`, and `sj next autorun-window --task 1.1 --brief re-review --since <R>` runs
- **THEN** the brief's `<commits>` are the short hashes of the `fix(AUTO-007)`, `style` and `fix(AUTO-007, AUTO-008)` commits in that order and not the `fix(AUTO-008)` one, and `<BASE>` is `<R>`'s
