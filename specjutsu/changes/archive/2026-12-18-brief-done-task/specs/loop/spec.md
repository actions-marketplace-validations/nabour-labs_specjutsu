## MODIFIED Requirements

### Requirement: sj next reports a named task
`sj next <change> --task <N>` SHALL report open task `<N>` of the change, in the same form as
the first open task. When the change has no open task `<N>`, it SHALL print
`sj: <change> has no open task <N>` and exit 2. With `--brief <stage>` and a named change, it
SHALL also accept a task `<N>` that is done, so a brief can be printed for a finished task.

#### Scenario: LOOP-131 sj next --task picks the task
- **WHEN** change `autorun-window` has open tasks 1.1 (AUTO-007) and 1.2 (AUTO-008), and `sj next autorun-window --task 1.2` and `sj next autorun-window --task 9.9` run
- **THEN** the first prints a line starting `task 1.2 ` with the text of AUTO-008 and nothing of AUTO-007, and the second prints `sj: autorun-window has no open task 9.9` and exits 2

#### Scenario: LOOP-157 A brief can be printed for a done task
- **WHEN** change `autorun-window` has task 1.1 (AUTO-007) done and task 1.2 (AUTO-008) open, after commit `B` the branch has `test(AUTO-007): red` and `feat(AUTO-007): green`, and `sj next autorun-window --task 1.1 --brief review` and `sj next autorun-window --task 1.1` run
- **THEN** the first prints a brief with `autorun-window, task 1.1` in its first line, AUTO-007's text, the short hashes of the red and green commits as `<commits>` and `B`'s short hash as `<BASE>`, and the second prints `sj: autorun-window has no open task 1.1` and exits 2
